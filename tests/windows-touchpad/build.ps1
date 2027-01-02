# Builds the virtual touchpad into target\windows-touchpad. It installs nothing. The driver kit of
# Microsoft is downloaded into the same folder, always the version that is named here.
#
# For another version, download it from https://www.nuget.org/packages/Microsoft.Windows.WDK.x64 and
# put its version and its SHA-256 here.
$version = '10.0.26100.6584'
$checksum = 'C393D03DFB640B5C92F546B32F6770EF68CD3AAF691956E7D66D8E2C28A1B55E'

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$to = Join-Path $root 'target\windows-touchpad'
Remove-Item -Recurse -Force $to -ErrorAction Ignore
New-Item -ItemType Directory -Force "$to\package", "$to\kit" | Out-Null

$file = "$to\kit.zip"
$id = 'microsoft.windows.wdk.x64'
& "$env:SystemRoot\System32\curl.exe" --fail --silent --show-error --location --retry 3 `
    --output $file "https://api.nuget.org/v3-flatcontainer/$id/$version/$id.$version.nupkg"
if ($LASTEXITCODE) { throw 'cannot download the driver kit' }
# Before anything of it runs.
$found = (Get-FileHash -Algorithm SHA256 $file).Hash
if ($found -ne $checksum) { throw "the driver kit is not ${version}: its SHA-256 is $found" }
& "$env:SystemRoot\System32\tar.exe" -xf $file -C "$to\kit"
if ($LASTEXITCODE) { throw 'cannot unpack the driver kit' }
$kit = "$to\kit\c"

$bytes = (Get-Content "$PSScriptRoot\..\vm\inside\touchpad.hex") -split '\s+' | Where-Object { $_ }
$text = "static const BYTE report_descriptor[] = {`n" + (($bytes | ForEach-Object { "0x$_" }) -join ',') + "`n};"
Set-Content -Encoding ascii "$to\descriptor.h" $text

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$studio = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $studio) { throw 'no compiler' }
$km = (Get-ChildItem "$kit\Include\*\km\hidport.h")[0].DirectoryName
# Only this header, because the others there are for the kernel.
Copy-Item "$km\hidport.h" $to
$compile = "cl /nologo /W4 /WX /wd4324 /O2 /MT /LD /D_AMD64_ /DUMDF_VERSION_MAJOR=2 /DUMDF_VERSION_MINOR=31 " +
    "/I`"$to`" /I`"$kit\Include\wdf\umdf\2.31`" `"$PSScriptRoot\driver.c`" /Fo`"$to\driver.obj`" " +
    "/Fe`"$to\package\OdialTouchpad.dll`" /link /EXPORT:FxDriverEntryUm /IMPLIB:`"$to\driver.lib`" " +
    "`"$kit\Lib\wdf\umdf\x64\2.31\WdfDriverStubUm.lib`" advapi32.lib ntdll.lib"
Set-Content -Encoding ascii "$to\build.cmd" "@call `"$studio\VC\Auxiliary\Build\vcvars64.bat`" >nul`r`n@$compile"
cmd /c "$to\build.cmd"
if ($LASTEXITCODE) { throw 'the driver does not compile' }

Copy-Item "$PSScriptRoot\driver.inf" "$to\package"
$inf2cat = (Get-ChildItem "$kit\bin\*\x86\Inf2Cat.exe")[0].FullName
& $inf2cat /driver:"$to\package" /os:ServerFE_X64,10_NI_X64
if ($LASTEXITCODE) { throw 'no catalog' }
Get-ChildItem "$to\package" | Format-Table Name, Length
