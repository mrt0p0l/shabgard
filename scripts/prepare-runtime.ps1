[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Destination
)

$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

function Get-VerifiedArchive {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string]$Url,
        [Parameter(Mandatory = $true)][string]$ExpectedSha256,
        [Parameter(Mandatory = $true)][string]$Path
    )

    $sources = @(
        $Url,
        ('https://gh-proxy.com/' + $Url),
        ('https://ghproxy.net/' + $Url)
    )
    $errors = New-Object System.Collections.Generic.List[string]

    foreach ($source in $sources) {
        Remove-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
        try {
            Write-Host "[runtime] Downloading $Name from $source ..."
            Invoke-WebRequest -Uri $source -OutFile $Path -UseBasicParsing -TimeoutSec 420 -Headers @{
                'User-Agent' = 'Mozilla/5.0 ShabgardBuild/1.44.3'
            }
            if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
                throw 'Download did not create an archive.'
            }

            $actual = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($actual -ne $ExpectedSha256.ToLowerInvariant()) {
                throw "SHA-256 mismatch. Expected $ExpectedSha256, got $actual."
            }
            Write-Host "[runtime] $Name SHA-256 verified."
            return
        }
        catch {
            $errors.Add(($source + ': ' + $_.Exception.Message))
            Remove-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
            Write-Warning "[runtime] Source rejected: $($_.Exception.Message)"
        }
    }

    throw "Could not download and verify $Name from any source:`n$($errors -join "`n")"
}

function Find-RequiredFile {
    param(
        [Parameter(Mandatory = $true)][string]$Root,
        [Parameter(Mandatory = $true)][string]$Name,
        [string]$PreferredPathPattern
    )

    $matches = @(Get-ChildItem -LiteralPath $Root -Filter $Name -File -Recurse)
    if ($PreferredPathPattern) {
        $preferred = @($matches | Where-Object { $_.FullName -match $PreferredPathPattern })
        if ($preferred.Count -gt 0) { return $preferred[0].FullName }
    }
    if ($matches.Count -gt 0) { return $matches[0].FullName }
    throw "$Name was not found in the verified upstream archive."
}

$work = Join-Path $env:TEMP ("shabgard-runtime-" + [Guid]::NewGuid().ToString('N'))
$stage = Join-Path $work 'stage'
$extract = Join-Path $work 'extract'
New-Item -ItemType Directory -Force -Path $stage, $extract | Out-Null

try {
    $xrayZip = Join-Path $work 'xray.zip'
    $xrayUrl = 'https://github.com/XTLS/Xray-core/releases/download/v26.11.9/Xray-windows-64.zip'
    $xrayHash = '1262522266337b824f07beb8e1375786b437683b3890105469088f8e17e0a69d'
    Get-VerifiedArchive -Name 'Xray 26.11.9' -Url $xrayUrl -ExpectedSha256 $xrayHash -Path $xrayZip
    $xrayExtract = Join-Path $extract 'xray'
    Expand-Archive -LiteralPath $xrayZip -DestinationPath $xrayExtract -Force
    $xrayExe = Find-RequiredFile -Root $xrayExtract -Name 'xray.exe'
    if ((Get-Item -LiteralPath $xrayExe).Length -lt 1000000) { throw 'Verified Xray executable is unexpectedly small.' }
    Copy-Item -LiteralPath $xrayExe -Destination (Join-Path $stage 'xray.exe') -Force
    $geoip = Get-ChildItem -LiteralPath $xrayExtract -Filter 'geoip.dat' -File -Recurse | Select-Object -First 1
    if ($geoip) { Copy-Item -LiteralPath $geoip.FullName -Destination (Join-Path $stage 'geoip.dat') -Force }

    $singBoxZip = Join-Path $work 'sing-box.zip'
    $singBoxUrl = 'https://github.com/SagerNet/sing-box/releases/download/v1.13.19/sing-box-1.13.19-windows-amd64.zip'
    $singBoxHash = 'e011a4def2f5e2b143ed54adb2b1a20a6be407806ab4442f3667f1dd817a2c8d'
    Get-VerifiedArchive -Name 'sing-box 1.13.19' -Url $singBoxUrl -ExpectedSha256 $singBoxHash -Path $singBoxZip
    $singBoxExtract = Join-Path $extract 'sing-box'
    Expand-Archive -LiteralPath $singBoxZip -DestinationPath $singBoxExtract -Force
    $singBoxExe = Find-RequiredFile -Root $singBoxExtract -Name 'sing-box.exe' -PreferredPathPattern '[\\/]windows[\\/]amd64[\\/]'
    if ((Get-Item -LiteralPath $singBoxExe).Length -lt 1000000) { throw 'Verified sing-box executable is unexpectedly small.' }
    Copy-Item -LiteralPath $singBoxExe -Destination (Join-Path $stage 'sing-box.exe') -Force

    $wintunZip = Join-Path $work 'wintun.zip'
    $wintunUrl = 'https://www.wintun.net/builds/wintun-0.14.1.zip'
    $wintunHash = '07c256185d6ee3652e09fa55c0b673e2624b565e02c4b9091c79ca7d2f24ef51'
    Get-VerifiedArchive -Name 'Wintun 0.14.1' -Url $wintunUrl -ExpectedSha256 $wintunHash -Path $wintunZip
    $wintunExtract = Join-Path $extract 'wintun'
    Expand-Archive -LiteralPath $wintunZip -DestinationPath $wintunExtract -Force
    $wintunDll = Find-RequiredFile -Root $wintunExtract -Name 'wintun.dll' -PreferredPathPattern '[\\/]amd64[\\/]'
    if ((Get-Item -LiteralPath $wintunDll).Length -lt 50000) { throw 'Verified amd64 wintun.dll is unexpectedly small.' }
    Copy-Item -LiteralPath $wintunDll -Destination (Join-Path $stage 'wintun.dll') -Force

    foreach ($required in @('xray.exe', 'sing-box.exe', 'wintun.dll')) {
        if (-not (Test-Path -LiteralPath (Join-Path $stage $required) -PathType Leaf)) {
            throw "Staging validation failed: $required is missing."
        }
    }

    New-Item -ItemType Directory -Force -Path $Destination | Out-Null
    foreach ($file in @('xray.exe', 'sing-box.exe', 'wintun.dll', 'geoip.dat')) {
        $source = Join-Path $stage $file
        if (Test-Path -LiteralPath $source -PathType Leaf) {
            Copy-Item -LiteralPath $source -Destination (Join-Path $Destination $file) -Force
        }
    }

    Write-Host ''
    Write-Host '[runtime] All required runtime files were verified and staged:'
    Get-ChildItem -LiteralPath $Destination -File |
        Where-Object { $_.Name -in @('xray.exe', 'sing-box.exe', 'wintun.dll', 'geoip.dat') } |
        Select-Object Name, Length | Format-Table -AutoSize
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
