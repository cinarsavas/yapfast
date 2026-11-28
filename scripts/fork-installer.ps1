# Makes the installer for a release built by scripts/fork-build, on Windows,
# as .github/workflows/fork-release.yml does on its Windows runner. Run it in
# PowerShell from the checkout:
#
#   powershell -ExecutionPolicy Bypass -File scripts\fork-installer.ps1 0.4.1-picker.2
#
# It installs Inno Setup 7.1.0 for this user the first time, checking its
# SHA-256, and puts Yapfast-VERSION-windows-x64-setup.exe beside the ZIP.
param([Parameter(Mandatory = $true)][string]$Version)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)
$dist = Resolve-Path "target\dist\discord"
$zip = Join-Path $dist "Yapfast-$Version-windows-x64.zip"
if (-not (Test-Path $zip)) { throw "No ${zip}: run scripts/fork-build $Version first" }

$iscc = Join-Path $env:LOCALAPPDATA "Programs\InnoSetup7\ISCC.exe"
if (-not (Test-Path $iscc)) {
    $url = "https://github.com/jrsoftware/issrc/releases/download/is-7_1_0/innosetup-7.1.0-x64.exe"
    $sha = "0362a383ed217d4c4239b5933866dd96d3eb2102737da92f80f6057a4b40df2f"
    $setup = Join-Path $env:TEMP "innosetup-7.1.0-x64.exe"
    Invoke-WebRequest $url -OutFile $setup
    if ((Get-FileHash $setup -Algorithm SHA256).Hash.ToLower() -ne $sha) { throw "Inno Setup doesn't match its pinned SHA-256" }
    $dir = Split-Path $iscc -Parent
    Start-Process -Wait -FilePath $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/CURRENTUSER', '/NORESTART', "/DIR=$dir", '/NOICONS'
    if (-not (Test-Path $iscc)) { throw "Inno Setup didn't install" }
}

$package = Join-Path $env:TEMP "yapfast-package-$Version"
if (Test-Path $package) { Remove-Item -Recurse -Force $package }
Expand-Archive $zip -DestinationPath $package
$source = (Resolve-Path (Join-Path $package "Yapfast-$Version-windows-x64")).Path
$number = $Version.Split('-')[0]
$license = (Resolve-Path LICENSE).Path
& $iscc /Q "/DAppVersion=$Version" "/DVersionNumber=$number" "/DSourceDir=$source" "/DLicenseFile=$license" "/O$dist" packaging\windows\yapfast.iss
if ($LASTEXITCODE -ne 0) { throw "ISCC failed" }
Remove-Item -Recurse -Force $package
Write-Host "Made $dist\Yapfast-$Version-windows-x64-setup.exe."
Write-Host "Next, in WSL: scripts/fork-sign $Version"
