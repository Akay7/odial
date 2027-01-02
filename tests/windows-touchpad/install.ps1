# Installs the virtual touchpad that build.ps1 made. It trusts a new certificate and adds a driver,
# so it only runs on the computers of GitHub, which are thrown away afterwards.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'This changes which drivers the computer trusts. It only runs on the computers of GitHub.'
}
if (-not ("$(bcdedit)" -match "testsigning\s+Yes")) {
    throw "Windows is not in test mode, which GitHub used to switch on."
}

$package = (Resolve-Path (Join-Path $PSScriptRoot '..\..\target\windows-touchpad\package')).Path
$certificate = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=odial test touchpad' `
    -CertStoreLocation Cert:\LocalMachine\My
$file = Join-Path $env:RUNNER_TEMP 'touchpad.cer'
Export-Certificate -Cert $certificate -FilePath $file | Out-Null
foreach ($store in 'Root', 'TrustedPublisher') {
    Import-Certificate -FilePath $file -CertStoreLocation "Cert:\LocalMachine\$store" | Out-Null
}
$signed = Set-AuthenticodeSignature -Certificate $certificate -HashAlgorithm SHA256 "$package\driver.cat"
"catalog: $($signed.Status)"

# Windows makes the names of the HID devices from the one that the device is created with, and odial
# looks for HID\ASCF1A03. Devcon would call it HIDCLASS.
Add-Type -Namespace Setup -Name Api -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct Device { public int Size; public Guid Class; public int Instance; public IntPtr Reserved; }
[DllImport("setupapi.dll", SetLastError = true)]
public static extern IntPtr SetupDiCreateDeviceInfoList(ref Guid type, IntPtr window);
[DllImport("setupapi.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern bool SetupDiCreateDeviceInfoW(
    IntPtr list, string name, ref Guid type, string description, IntPtr window, int flags, ref Device device);
[DllImport("setupapi.dll", SetLastError = true)]
public static extern bool SetupDiSetDeviceRegistryPropertyW(
    IntPtr list, ref Device device, int property, byte[] data, int length);
[DllImport("setupapi.dll", SetLastError = true)]
public static extern bool SetupDiCallClassInstaller(int function, IntPtr list, ref Device device);
public static void Create(string name) {
    Guid type = new Guid("745a17a0-74d3-11d0-b6fe-00a0c90f57da");
    Device device = new Device();
    device.Size = Marshal.SizeOf(device);
    IntPtr list = SetupDiCreateDeviceInfoList(ref type, IntPtr.Zero);
    byte[] id = System.Text.Encoding.Unicode.GetBytes("root\\" + name + "\0\0");
    // 1: Windows adds a number to the name. 1: the hardware ID. 0x19: register the device.
    if (!SetupDiCreateDeviceInfoW(list, name, ref type, null, IntPtr.Zero, 1, ref device)
        || !SetupDiSetDeviceRegistryPropertyW(list, ref device, 1, id, id.Length)
        || !SetupDiCallClassInstaller(0x19, list, ref device))
        throw new System.ComponentModel.Win32Exception();
}
'@
[Setup.Api]::Create('ASCF1A03')
pnputil /add-driver "$package\driver.inf" /install
"pnputil: $LASTEXITCODE"
Start-Sleep 5
pnputil /enum-devices /class HIDClass /connected
pnputil /enum-devices /class Mouse /connected
if (-not (Get-PnpDevice -PresentOnly | Where-Object InstanceId -like 'HID\ASCF1A03*')) {
    throw 'the touchpad is not there'
}
