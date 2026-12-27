# Puts Inno Setup, which makes the installer, into target\inno-setup. It always is the version that
# is named here, whatever the computer has. It needs no administrator, but it does install a
# program for the user, so it is meant for GitHub's computers.
#
# To change the version, change all three lines below. The checksum is that of the file on
# https://github.com/jrsoftware/issrc/releases, after a look at its signature.
[CmdletBinding()]
param(
    # A file that was downloaded before. Without one, it is downloaded.
    [string]$File,
    # To see that a wrong one is noticed.
    [string]$Checksum = '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0'
)
$version = '7.1.1'
$address = 'https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe'

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$target = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\target'))
$folder = Join-Path $target 'inno-setup'
if (-not $File) {
    New-Item -ItemType Directory -Force $target | Out-Null
    $File = Join-Path $target "innosetup-$version.exe"
    # Part of Windows, and faster than Invoke-WebRequest.
    & "$env:SystemRoot\System32\curl.exe" --fail --silent --show-error --location --retry 3 `
        --output $File $address
    if ($LASTEXITCODE -ne 0) { throw "cannot download $address" }
}

# Before anything of it runs.
$found = (Get-FileHash -Algorithm SHA256 -LiteralPath $File).Hash
if ($found -ne $Checksum) {
    throw "$File is not Inno Setup ${version}: its SHA-256 is $found, not $Checksum"
}

$options = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', "/DIR=`"$folder`""
$setup = Start-Process -FilePath $File -ArgumentList $options -Wait -PassThru
if ($setup.ExitCode -ne 0) { throw "Inno Setup was not installed: status $($setup.ExitCode)" }
$compiler = Join-Path $folder 'ISCC.exe'
if (-not (Test-Path -LiteralPath $compiler)) { throw "$compiler is missing" }
Write-Output "Inno Setup $version is in $folder"
