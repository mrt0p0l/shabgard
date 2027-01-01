param(
    [Parameter(Mandatory = $true)]
    [string]$Destination
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
# Windows PowerShell 5.1 may otherwise negotiate an obsolete TLS default.
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# Official NSIS 3.13 binary ZIP. The SHA-256 is pinned so the build helper
# never executes an unverified compiler downloaded at build time.
$version = '3.13'
$expectedSha256 = 'ba63dffc4410ee89193e1cb5a41989991bd77c61068da17e3156d136b7b0b3d8'
$urls = @(
    'https://downloads.sourceforge.net/project/nsis/NSIS%203/3.13/nsis-3.13.zip',
    'https://sourceforge.net/projects/nsis/files/NSIS%203/3.13/nsis-3.13.zip/download'
)

$cacheRoot = Join-Path $env:TEMP 'Shabgard-BuildTools'
$archivePath = Join-Path $cacheRoot "nsis-$version.zip"
$extractPath = Join-Path $cacheRoot "nsis-$version-extracted"
$destinationPath = [System.IO.Path]::GetFullPath($Destination)

New-Item -ItemType Directory -Force -Path $cacheRoot | Out-Null

function Test-NsisArchive([string]$Path, [string]$ExpectedHash) {
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { return $false }
    $item = Get-Item -LiteralPath $Path
    if ($item.Length -lt 500000 -or $item.Length -gt 67108864) { return $false }
    $actual = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    return $actual -eq $ExpectedHash
}

if (-not (Test-NsisArchive -Path $archivePath -ExpectedHash $expectedSha256)) {
    Remove-Item -LiteralPath $archivePath -Force -ErrorAction SilentlyContinue
    $downloaded = $false
    foreach ($url in $urls) {
        try {
            Write-Host "Downloading NSIS $version from the official project mirror..."
            Invoke-WebRequest -Uri $url -OutFile $archivePath -UseBasicParsing -TimeoutSec 180
            if (-not (Test-NsisArchive -Path $archivePath -ExpectedHash $expectedSha256)) {
                Remove-Item -LiteralPath $archivePath -Force -ErrorAction SilentlyContinue
                throw 'NSIS archive SHA-256 did not match the pinned value.'
            }
            $downloaded = $true
            break
        }
        catch {
            Remove-Item -LiteralPath $archivePath -Force -ErrorAction SilentlyContinue
            Write-Warning "Download attempt failed: $($_.Exception.Message)"
        }
    }

    if (-not $downloaded) {
        throw 'Could not download a verified NSIS archive from SourceForge. Check the network/proxy and run build.bat again.'
    }
}
else {
    Write-Host "Using cached, SHA-256-verified NSIS $version archive."
}

Remove-Item -LiteralPath $extractPath -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $extractPath | Out-Null
Expand-Archive -LiteralPath $archivePath -DestinationPath $extractPath -Force

$makensis = Get-ChildItem -LiteralPath $extractPath -Filter 'makensis.exe' -File -Recurse |
    Select-Object -First 1
if (-not $makensis) {
    throw 'The verified NSIS archive did not contain makensis.exe.'
}

# Find the NSIS root (the folder that contains Include/ and Stubs/), rather
# than assuming a particular archive layout (root or bin/).
$nsisRoot = $makensis.Directory
while ($nsisRoot -and
       (-not (Test-Path -LiteralPath (Join-Path $nsisRoot.FullName 'Include') -PathType Container) -or
        -not (Test-Path -LiteralPath (Join-Path $nsisRoot.FullName 'Stubs') -PathType Container))) {
    $nsisRoot = $nsisRoot.Parent
}
if (-not $nsisRoot) {
    throw 'NSIS archive layout is incomplete: Include/ or Stubs/ was not found.'
}

if (Test-Path -LiteralPath $destinationPath) {
    Remove-Item -LiteralPath $destinationPath -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $destinationPath | Out-Null
Copy-Item -Path (Join-Path $nsisRoot.FullName '*') -Destination $destinationPath -Recurse -Force

$installedMakensis = Get-ChildItem -LiteralPath $destinationPath -Filter 'makensis.exe' -File -Recurse |
    Select-Object -First 1
if (-not $installedMakensis) {
    throw 'NSIS extraction completed, but makensis.exe was not found in the destination.'
}

Write-Host "NSIS $version is ready: $($installedMakensis.FullName)"
Write-Host "Pinned SHA-256: $expectedSha256"
