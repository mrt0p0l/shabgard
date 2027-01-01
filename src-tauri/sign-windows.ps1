# Authenticode signing for the Shabgard exe and installer.
# Called by bundle.windows.signCommand in tauri.conf.json (%1 = file to sign).
#
# The certificate comes from the environment so no private key enters the repo:
#   SHABGARD_PFX              path to a .pfx file
#   SHABGARD_PFX_PASS         password for the .pfx (optional)
#   SHABGARD_CERT_THUMBPRINT  instead of a pfx: thumbprint of a cert in Cert:\CurrentUser\My
# With neither set the build continues unsigned (exit 0).
# ASCII only: Windows PowerShell reads BOM-less scripts as ANSI.
param([Parameter(Mandatory = $true)][string]$File)

$ErrorActionPreference = "Stop"

function Find-SignTool {
    $root = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
    if (Test-Path $root) {
        $c = Get-ChildItem $root -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match '\\x64\\' } |
            Sort-Object FullName -Descending | Select-Object -First 1
        if ($c) { return $c.FullName }
    }
    # Do not resolve a code-signing executable through PATH. Only accept the
    # Windows SDK installation under Program Files (x86), otherwise fail closed.
    throw "signtool.exe not found in the Windows SDK - install the Windows SDK"
}

$pfx = $env:SHABGARD_PFX
$pfxPass = $env:SHABGARD_PFX_PASS
$thumb = $env:SHABGARD_CERT_THUMBPRINT

if (-not $pfx -and -not $thumb) {
    Write-Host "[sign] no certificate configured (SHABGARD_PFX / SHABGARD_CERT_THUMBPRINT) - building unsigned: $File"
    exit 0
}

$signTool = Find-SignTool
$signArgs = @("sign", "/fd", "sha256", "/tr", "http://timestamp.digicert.com", "/td", "sha256", "/d", "Shabgard")
if ($pfx) {
    if (-not (Test-Path $pfx)) { throw "PFX file not found: $pfx" }
    $signArgs += @("/f", $pfx)
    if ($pfxPass) { $signArgs += @("/p", $pfxPass) }
} else {
    $signArgs += @("/sha1", $thumb)
}
$signArgs += $File

& $signTool @signArgs
if ($LASTEXITCODE -ne 0) { throw "signing failed (exit $LASTEXITCODE): $File" }

# verify /pa fails on a self-signed cert (untrusted root); report it without failing the build.
& $signTool verify /pa /q $File
if ($LASTEXITCODE -ne 0) {
    Write-Host "[sign] signed, but the certificate chain is not trusted (test/self-signed cert): $File"
} else {
    Write-Host "[sign] signed and chain verified: $File"
}
