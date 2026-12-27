# Builds the three programs and packs them into the installer for Windows:
#
#   target\installer\odial-<version>-x86_64-windows-setup.exe, and a .sha256 beside it
#   target\installer-too-old\too-old-setup.exe, only for test-installer.ps1
#
# It needs Rust with the MSVC toolchain, Python and Inno Setup, see inno-setup.ps1. It installs
# nothing, and runs nothing of what it has built.
[CmdletBinding()]
param(
    # The compiler of Inno Setup. Without it, the one from inno-setup.ps1.
    [string]$Iscc,
    [string]$Python = 'python'
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$triple = 'x86_64-pc-windows-msvc'
$names = 'odial', 'odial-display', 'odial-settings'

function Assert-Success([string]$What) {
    if ($LASTEXITCODE -ne 0) { throw "$What failed with status $LASTEXITCODE" }
}

# Rust's programs usually need libraries that come with Visual Studio and not with Windows. A test
# on GitHub would not notice that, because its computers have them.
function Assert-Independent([string]$Program) {
    # Every byte becomes one letter.
    $latin = [Text.Encoding]::GetEncoding(28591)
    $content = $latin.GetString([IO.File]::ReadAllBytes($Program))
    $found = [regex]::Matches($content, '(?i)(vcruntime|msvcp|concrt)\d+\w*\.dll')
    if ($found.Count -gt 0) {
        $libraries = ($found | ForEach-Object { $_.Value } | Sort-Object -Unique) -join ', '
        throw "$Program needs $libraries, which is not part of Windows"
    }
}

# Not above, because Windows PowerShell does not know the folder there yet.
if (-not $Iscc) { $Iscc = Join-Path $PSScriptRoot '..\..\target\inno-setup\ISCC.exe' }
if (-not (Test-Path -LiteralPath $Iscc)) { throw "$Iscc is missing, see inno-setup.ps1" }
$Iscc = (Resolve-Path -LiteralPath $Iscc).ProviderPath
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).ProviderPath
$flags = $env:RUSTFLAGS
Push-Location -LiteralPath $root
try {
    # Puts the C library into the programs. Not in .cargo\config.toml, because sources.sh makes
    # that folder itself.
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    # One by one, for the same reason as in packaging/odial.spec
    foreach ($name in $names) {
        cargo build --release --locked --target $triple --target-dir target -p $name
        Assert-Success "building $name"
    }
    $programs = Join-Path $root "target\$triple\release"
    foreach ($name in $names) { Assert-Independent (Join-Path $programs "$name.exe") }

    $metadata = cargo metadata --no-deps --locked --format-version 1 | Out-String | ConvertFrom-Json
    Assert-Success 'cargo metadata'
    $version = ($metadata.packages | Where-Object { $_.name -eq 'odial' }).version

    # Not with >, because Windows PowerShell changes the encoding then.
    $notices = Join-Path $root 'target\THIRD-PARTY.txt'
    $run = @{ NoNewWindow = $true; Wait = $true; PassThru = $true; RedirectStandardOutput = $notices }
    $script = Start-Process -FilePath $Python -ArgumentList 'packaging\notices.py' @run
    if ($script.ExitCode -ne 0) { throw "packaging\notices.py failed with $($script.ExitCode)" }

    function New-Setup([string]$Folder, [string]$Name, [string[]]$Options) {
        $folder = Join-Path $root "target\$Folder"
        # Nothing of an earlier version may be published with it.
        if (Test-Path -LiteralPath $folder) { Remove-Item -Recurse -Force -LiteralPath $folder }
        New-Item -ItemType Directory $folder | Out-Null
        # Not quiet, because it would not show warnings then.
        & $Iscc "/DVersion=$version" "/DPrograms=$programs" "/DNotices=$notices" $Options `
            "/O$folder" "/F$Name" packaging\windows\odial.iss | Out-Host
        Assert-Success 'ISCC'
        Join-Path $folder "$Name.exe"
    }
    $setup = New-Setup 'installer' "odial-$version-x86_64-windows-setup" @()
    # No Windows is as new as this one asks for.
    New-Setup 'installer-too-old' 'too-old-setup' '/DMinimum=10.0.65000' | Out-Null

    # As sha256sum writes it for the archive for Linux.
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $setup).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText("$setup.sha256", "$hash  $(Split-Path -Leaf $setup)`n")
    Write-Output "built $setup ($([math]::Round((Get-Item -LiteralPath $setup).Length / 1MB, 1)) MB)"
}
finally {
    $env:RUSTFLAGS = $flags
    Pop-Location
}
