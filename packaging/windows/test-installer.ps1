# Installs odial and checks what the specs of `installation` and `asus-dial` promise, with
# stand-ins for the services of ASUS and a user that only exists for this.
#
# It changes the computer: only for GitHub's computers, which are thrown away. It refuses
# elsewhere. The logs of Setup are in target\installer-check.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Setup,
    # The one from build-installer.ps1 that no Windows is new enough for.
    [Parameter(Mandatory = $true)][string]$TooOld
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$app = Join-Path $env:ProgramFiles 'odial'
$shortcut = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\odial settings.lnk'
$run = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run'
$approved = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
$uninstall = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
$entry = "$uninstall\{41434A15-BD4E-433A-A7B7-D8AB832A4D91}_is1"
$notes = 'HKLM:\SOFTWARE\odial'
$services = 'HKLM:\SYSTEM\CurrentControlSet\Services'
$dial = 'ASUSDialService'
$driver = 'AsusDialPadService'
$unattended = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
# Their files are in use while they run.
$programs = 'odial.exe', 'odial-display.exe', 'odial-settings.exe'

# Looking

function Get-Value([string]$Key, [string]$Name) {
    $item = Get-Item -LiteralPath $Key -ErrorAction SilentlyContinue
    if ($null -ne $item) { $item.GetValue($Name) }
}

# Why this must not run here. Nothing if it may.
function Get-Refusal([string]$Ci, [string]$Actions, [string]$Runner) {
    # Not on a computer of somebody that only takes work from GitHub, either.
    if ($Ci -ne 'true' -or $Actions -ne 'true' -or $Runner -ne 'github-hosted') {
        return "this changes the computer, so it only runs on GitHub's own ones"
    }
    if ((Test-Path -LiteralPath $app) -or (Test-Path -LiteralPath $entry) -or
        $null -ne (Get-Value $run 'odial')) {
        return 'odial is already installed on this computer'
    }
    foreach ($name in $dial, $driver) {
        if (Test-Path -LiteralPath "$services\$name") { return "this computer has $name of ASUS" }
    }
    $user = New-Object Security.Principal.WindowsPrincipal(
        [Security.Principal.WindowsIdentity]::GetCurrent())
    if (-not $user.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        return 'it needs the rights of an administrator'
    }
}

function Expect([string]$What, $Expected, $Actual) {
    $Expected = @($Expected) -join ', '
    $Actual = @($Actual) -join ', '
    if ($Expected -cne $Actual) { throw "FAILED: ${What}: expected '$Expected', got '$Actual'" }
    Write-Output "ok: $What"
}

# Asks again until it is true, for some seconds.
function Wait-Until([int]$Seconds, [scriptblock]$Condition) {
    $end = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Condition)) {
        if ((Get-Date) -gt $end) { return $false }
        Start-Sleep -Milliseconds 200
    }
    $true
}

# The numbers of the installed programs that run with one of these names.
function Get-Running([string[]]$Names) {
    $all = Get-CimInstance Win32_Process
    $all | Where-Object { $_.ExecutablePath -and $Names -contains $_.Name -and
        (Split-Path -Parent $_.ExecutablePath) -eq $app } | ForEach-Object { $_.ProcessId }
}

function Get-InstalledFiles {
    $files = Get-ChildItem -LiteralPath $app -Recurse -File | Where-Object {
        $_.Name -notlike 'unins000.*'
    }
    $files | ForEach-Object { $_.FullName.Substring($app.Length + 1) } | Sort-Object
}

# Such as "2 0 Running": the start type, whether it is delayed, and the state. Without
# Get-Service, because that keeps a service that is deleted.
function Get-Facts([string]$Name) {
    $key = "$services\$Name"
    if (-not (Test-Path -LiteralPath $key)) { return 'missing' }
    $service = Get-CimInstance Win32_Service -Filter "Name = '$Name'"
    $state = if ($service) { $service.State } else { 'unknown' }
    '{0} {1} {2}' -f (Get-Value $key 'Start'), [int](Get-Value $key 'DelayedAutostart'), $state
}

# Doing

# Not with -Wait: that would also wait for odial, which Setup starts.
function Wait-Status($Process, [int]$Seconds) {
    # Without this, the status is not kept.
    $null = $Process.Handle
    if (-not $Process.WaitForExit($Seconds * 1000)) {
        $Process.Kill()
        throw "$($Process.ProcessName) does not end"
    }
    $Process.ExitCode
}

$script:logs = 0
function Invoke-Setup([string]$File, [string[]]$Options = @()) {
    $script:logs++
    $log = Join-Path $work ('{0:d2}-{1}.log' -f $script:logs, (Split-Path -Leaf $File))
    $options = $unattended + "/LOG=`"$log`"" + $Options
    Wait-Status (Start-Process -FilePath $File -ArgumentList $options -PassThru) 180
}

function Install([string[]]$Options = @()) {
    Expect "Setup $Options" 0 (Invoke-Setup $Setup $Options)
}

function Uninstall {
    Expect 'uninstalling' 0 (Invoke-Setup (Join-Path $app 'unins000.exe'))
    # Its status comes shortly before the last file is gone.
    Expect 'the folder is gone' $true (Wait-Until 10 { -not (Test-Path -LiteralPath $app) })
}

# Starts a line for cmd as the other user, with pipes of its own, so that odial accepts the rights
# and the session of this computer.
function Start-AsUser([string]$Line) {
    $file = Join-Path $shared ([guid]::NewGuid().ToString() + '.cmd')
    $text = "@echo off`r`nset ODIAL_PIPES=odial-check`r`n$Line`r`nexit /b %errorlevel%`r`n"
    [IO.File]::WriteAllText($file, $text)
    $start = @{
        FilePath = "$env:SystemRoot\System32\cmd.exe"
        ArgumentList = "/d /c `"$file`""
        Credential = $credential
        LoadUserProfile = $true
        WorkingDirectory = $shared
        PassThru = $true
    }
    Start-Process @start
}

# The status and what was printed.
function Invoke-AsUser([string]$Line) {
    $output = Join-Path $shared 'output.txt'
    # In brackets, because the line can send its output elsewhere itself.
    $status = Wait-Status (Start-AsUser "($Line) > `"$output`" 2>&1") 60
    # As a text, because Windows PowerShell has nothing at all for an empty file.
    "$status " + "$(Get-Content -LiteralPath $output -Raw)".Trim()
}

function Start-Session {
    Start-AsUser "`"$app\odial.exe`" --session" | Out-Null
    Expect 'odial --session has started' $true (Wait-Until 20 { @(Get-Running 'odial.exe').Count -gt 0 })
}

function New-Dial([string]$Kind, [bool]$IsRunning) {
    if (-not (Test-Path -LiteralPath "$services\$dial")) {
        sc.exe create $dial binPath= "$standIn $dial" | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "cannot make $dial" }
    }
    sc.exe config $dial start= $Kind | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "cannot change $dial" }
    if ($IsRunning) { sc.exe start $dial | Out-Null } else { sc.exe stop $dial | Out-Null }
    $state = if ($IsRunning) { 'Running' } else { 'Stopped' }
    if (-not (Wait-Until 20 { (Get-Facts $dial).EndsWith($state) })) { throw "$dial is not $state" }
}

# The parts

function Test-TooOld {
    Expect 'an older Windows is refused' 1 (Invoke-Setup $TooOld)
    Expect 'nothing was installed' $false ((Test-Path -LiteralPath $app) -or (Test-Path $entry))
}

# The last lines of Setup's log have this text.
function Expect-Logged([string]$What, [string]$Text) {
    $log = Get-ChildItem -LiteralPath $work -Filter '*.log' | Sort-Object Name | Select-Object -Last 1
    $told = Select-String -LiteralPath $log.FullName -SimpleMatch $Text
    Expect $What $true ($null -ne $told)
}

function Test-First {
    # Every user could change the programs there.
    $unsafe = "$env:SystemDrive\odial-check"
    Expect "Setup refuses $unsafe" 7 (Invoke-Setup $Setup "/DIR=`"$unsafe`"")
    # Setup itself has another status for this one.
    $status = Invoke-Setup $Setup "/DIR=`"$env:ProgramFiles\..\odial-check`""
    Expect 'also if it is named in another way' $true ($status -ne 0)
    Expect 'nothing is there' $false (Test-Path -LiteralPath $unsafe)
    Install
    $expected = 'LICENSE', 'LICENSES\Apache-2.0.txt', 'LICENSES\Fluent-icons-MIT.txt',
        'LICENSES\GPL-3.0-or-later.txt', 'THIRD-PARTY.txt', 'default.toml', 'odial-display.exe',
        'odial-settings.exe', 'odial.exe' | Sort-Object
    Expect 'exactly these files' $expected (Get-InstalledFiles)
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    Expect 'the settings are in the Start menu' "$app\odial-settings.exe" $link.TargetPath
    Expect 'odial starts at sign-in' "`"$app\odial.exe`" --autostart" (Get-Value $run 'odial')
    $shown = 'DisplayName', 'DisplayVersion', 'Publisher' | ForEach-Object { Get-Value $entry $_ }
    Expect 'it is among the installed apps' 'odial', $version, 'odial' $shown
    $names = $programs | ForEach-Object {
        $about = (Get-Item -LiteralPath "$app\$_").VersionInfo
        "$($about.FileDescription) $($about.ProductVersion)"
    }
    $expected = "odial $version", "odial display $version", "odial settings $version"
    Expect 'Windows knows the names and versions of the programs' $expected $names
    $notices = Get-Content -LiteralPath "$app\THIRD-PARTY.txt" -Encoding UTF8
    $first = $notices | Where-Object { $_ -like 'Rust standard library*' } | Select-Object -First 1
    Expect 'the notices are included' 'Rust standard library (MIT OR Apache-2.0)' $first
    Expect 'no service was made' 'missing, missing' ((Get-Facts $dial), (Get-Facts $driver))

    # What Windows says about this script also counts for Setup.
    $session = (Get-Process -Id $PID).SessionId
    $elevation = [Token]::Elevation()
    Write-Output "note: session $session, elevation type $elevation (2: by a prompt)"
    if ($session -eq 0 -or $elevation -eq 2) {
        Expect 'odial does not run as administrator' 0 @(Get-Running $programs).Count
    }
    else {
        Write-Output 'note: this computer has no prompts, so odial may run as administrator here'
        & "$app\odial.exe" --stop | Out-Null
    }
    Expect 'nothing runs before the next part' $true (
        Wait-Until 15 { @(Get-Running $programs).Count -eq 0 })
}

function Test-Rights {
    $before = Get-FileHash -LiteralPath "$app\odial.exe"
    Invoke-AsUser "echo x>`"$app\new.txt`"" | Out-Null
    Invoke-AsUser "echo x>>`"$app\odial.exe`"" | Out-Null
    Invoke-AsUser "del /f /q `"$app\LICENSE`"" | Out-Null
    Expect 'a user cannot add a file' $false (Test-Path -LiteralPath "$app\new.txt")
    Expect 'a user cannot delete a file' $true (Test-Path -LiteralPath "$app\LICENSE")
    $after = Get-FileHash -LiteralPath "$app\odial.exe"
    Expect 'a user cannot change a program' $before.Hash $after.Hash
}

function Test-Programs {
    foreach ($program in $programs) {
        $name = [IO.Path]::GetFileNameWithoutExtension($program)
        $said = Invoke-AsUser "`"$app\$program`" --version"
        Expect "$name runs as a user" "0 $name $version" $said
    }
    $folder = '%APPDATA%\odial'
    $said = Invoke-AsUser "mkdir `"$folder`" & copy `"$app\default.toml`" `"$folder\config.toml`""
    Expect 'a user can start with the installed defaults' '0' $said.Substring(0, 1)
    $said = Invoke-AsUser "`"$app\odial.exe`" --check"
    Expect 'odial reads them' '0 The configuration is valid.' $said
    Start-Session
    Start-Sleep -Seconds 5
    Expect 'odial --session keeps running' $true (@(Get-Running 'odial.exe').Count -gt 0)
    Write-Output "note: the display runs here: $(@(Get-Running 'odial-display.exe').Count -gt 0)"
}

function Test-Update {
    # odial of a user, and its window if this computer can show one.
    Start-Session
    Start-AsUser "`"$app\odial-settings.exe`"" | Out-Null
    Start-Sleep -Seconds 4
    Write-Output "note: the settings window runs here: $(@(Get-Running 'odial-settings.exe').Count -gt 0)"
    # A program with the same name in another folder is not ours.
    $elsewhere = Join-Path $work 'elsewhere'
    New-Item -ItemType Directory $elsewhere | Out-Null
    Copy-Item -LiteralPath $standIn -Destination "$elsewhere\odial.exe"
    $other = Start-Process -FilePath "$elsewhere\odial.exe" -ArgumentList 'wait' -PassThru
    $before = @(Get-Running $programs)
    Expect 'something runs' $true ($before.Count -gt 0)
    Add-Content -LiteralPath "$app\default.toml" -Value '# changed'

    Install
    $left = @(Get-Running $programs | Where-Object { $before -contains $_ })
    Expect 'the old programs have ended' 0 $left.Count
    $original = Join-Path $root 'config\default-windows.toml'
    $files = $original, "$app\default.toml" | ForEach-Object { (Get-FileHash -LiteralPath $_).Hash }
    Expect 'the changed file was replaced' $files[0] $files[1]
    $log = Get-ChildItem -LiteralPath $work -Filter '*.log' | Sort-Object Name | Select-Object -Last 1
    $restart = Select-String -LiteralPath $log.FullName -Pattern 'Need to restart Windows\? Yes'
    Expect 'no restart is needed' $null $restart
    Expect 'a program elsewhere goes on' $false $other.HasExited
    $other.Kill()

    # A file that cannot be replaced
    $held = [IO.File]::Open("$app\THIRD-PARTY.txt", 'Open', 'Read', 'Read')
    try { $status = Invoke-Setup $Setup } finally { $held.Dispose() }
    Expect 'Setup fails if it cannot replace a file' $true ($status -ne 0)
    Expect-Logged 'Setup says that it is not complete' 'odial is not completely installed'
    Install
    Expect 'the next Setup repairs it' "`"$app\odial.exe`" --autostart" (Get-Value $run 'odial')
}

# What Windows does at sign-in. If odial went on running, this would end it and fail.
function Expect-NoStart([string]$What) {
    $start = Start-Process -FilePath "$app\odial.exe" -ArgumentList '--autostart' `
        -WindowStyle Hidden -PassThru
    Expect $What 0 (Wait-Status $start 20)
    Expect 'nothing runs after that' 0 @(Get-Running $programs).Count
}

# Setup starts odial for its own user, so this is not the user from above.
function Test-UpdateWithoutStart {
    if ((Get-Process -Id $PID).SessionId -eq 0 -or [Token]::Elevation() -eq 2) {
        Write-Output 'note: odial does not run for this user, so there is nothing to start again'
        return
    }
    # The last Setup has started it again.
    & "$app\odial.exe" --stop | Out-Null
    Expect 'nothing runs at first' $true (Wait-Until 15 { @(Get-Running $programs).Count -eq 0 })
    & "$app\odial.exe" --autostart off | Out-Null
    Expect-NoStart 'the start is switched off'
    Start-Process -FilePath "$app\odial.exe" -ArgumentList '--session' -WindowStyle Hidden
    Start-Sleep -Seconds 5
    Expect 'odial runs nevertheless' $true (@(Get-Running 'odial.exe').Count -gt 0)
    $before = @(Get-Running 'odial.exe')
    Install
    $new = @(Get-Running 'odial.exe' | Where-Object { $before -notcontains $_ })
    Expect 'it runs again after an update' $true ($new.Count -gt 0)

    & "$app\odial.exe" --stop | Out-Null
    Expect 'odial is stopped' $true (Wait-Until 15 { @(Get-Running $programs).Count -eq 0 })
    Expect-NoStart 'the start is still switched off'
    foreach ($wish in 'off', 'on') {
        & "$app\odial.exe" --autostart $wish | Out-Null
        Install
        Expect-Logged 'Setup says so' 'odial did not run before'
        Start-Sleep -Seconds 3
        Expect "whoever has stopped it is left alone, start $wish" 0 @(Get-Running $programs).Count
    }
}

function Test-Uninstall {
    Start-Session
    if (-not (Test-Path -LiteralPath $approved)) { New-Item -Path $approved | Out-Null }
    Set-ItemProperty -LiteralPath $approved -Name 'odial' -Type Binary -Value ([byte[]](3, 0, 0, 0))
    Uninstall
    Expect 'nothing runs' 0 @(Get-Running $programs).Count
    Expect 'the shortcut is gone' $false (Test-Path -LiteralPath $shortcut)
    Expect 'odial does not start any more' $null (Get-Value $run 'odial')
    Expect 'what was switched off is forgotten' $null (Get-Value $approved 'odial')
    Expect 'it is not among the installed apps' $false (Test-Path -LiteralPath $entry)
    $said = Invoke-AsUser 'type "%APPDATA%\odial\config.toml"'
    Expect 'the configuration of the user stays' '0' $said.Substring(0, 1)
}

function Test-AsusDial {
    sc.exe create $driver binPath= "$standIn $driver" start= auto | Out-Null
    sc.exe start $driver | Out-Null
    New-Dial 'auto' $true
    $on = '2 0 Running'
    $off = '4 0 Stopped'

    Install
    Expect 'nobody asked, so it stays on' $on (Get-Facts $dial)
    Install '/MERGETASKS=!asusdial'
    Expect 'declined, so it stays on' $on (Get-Facts $dial)
    Expect 'there is no note' $false (Test-Path -LiteralPath $notes)
    Install '/MERGETASKS=asusdial'
    Expect 'it is switched off' $off (Get-Facts $dial)
    Install
    Install '/MERGETASKS=asusdial'
    Expect 'two updates leave it off' $off (Get-Facts $dial)
    Uninstall
    Expect 'uninstalling switches it on' $on (Get-Facts $dial)
    Expect 'the note is gone' $false (Test-Path -LiteralPath $notes)

    # An update of ASUS brings it back in another way. The first note counts.
    Install '/MERGETASKS=asusdial'
    New-Dial 'demand' $true
    Install
    Expect 'an update asks before it switches it off again' '3 0 Running' (Get-Facts $dial)
    Install '/MERGETASKS=asusdial'
    Expect 'it is switched off again' $off (Get-Facts $dial)
    Uninstall
    Expect 'it is as before the first installation' $on (Get-Facts $dial)

    New-Dial 'demand' $false
    Install '/MERGETASKS=asusdial'
    Expect 'one that did not run is switched off' $off (Get-Facts $dial)
    Uninstall
    Expect 'it is as before, and does not run' '3 0 Stopped' (Get-Facts $dial)

    New-Dial 'auto' $true
    Install '/MERGETASKS=asusdial'
    sc.exe config $dial start= demand | Out-Null
    Uninstall
    Expect 'whoever changed it meanwhile keeps that' '3 0 Stopped' (Get-Facts $dial)
    Expect 'the note is gone, too' $false (Test-Path -LiteralPath $notes)

    New-Dial 'disabled' $false
    Install '/MERGETASKS=asusdial'
    Expect 'there is nothing to switch off' $false (Test-Path -LiteralPath $notes)
    Uninstall
    Expect 'whoever switched it off keeps that' $off (Get-Facts $dial)

    # One that does not end, and what it has started
    New-Dial 'auto' $false
    sc.exe config $dial binPath= "$standIn $dial stubborn" | Out-Null
    New-Dial 'auto' $true
    $folder = Join-Path $env:ProgramFiles 'ASUS\odial-check'
    $others = $folder, $work | ForEach-Object {
        New-Item -ItemType Directory -Force $_ | Out-Null
        Copy-Item -LiteralPath $standIn -Destination "$_\AsusDialAgent.exe"
        Start-Process -FilePath "$_\AsusDialAgent.exe" -ArgumentList 'wait' -PassThru
    }
    Install '/MERGETASKS=asusdial'
    Expect 'it is off after a restart' '4 0 Running' (Get-Facts $dial)
    Expect-Logged 'Setup says so' 'off after the next restart'
    Expect 'only the program of ASUS was ended' $true, $false ($others | ForEach-Object { $_.HasExited })
    $others[1].Kill()
    Uninstall
    Expect 'it is on again' $on (Get-Facts $dial)
    $service = Get-CimInstance Win32_Service -Filter "Name = '$dial'"
    Stop-Process -Force -Id $service.ProcessId
    sc.exe config $dial binPath= "$standIn $dial" | Out-Null

    New-Dial 'delayed-auto' $true
    Install '/MERGETASKS=asusdial'
    Expect 'one that starts late is switched off' '4' (Get-Facts $dial).Substring(0, 1)
    Uninstall
    Expect 'it starts late again' '2 1 Running' (Get-Facts $dial)

    New-Dial 'auto' $true
    Install '/MERGETASKS=asusdial'
    sc.exe delete $dial | Out-Null
    Expect 'the software of ASUS is removed' $true (
        Wait-Until 20 { (Get-Facts $dial) -eq 'missing' })
    Uninstall
    Expect 'nothing of ASUS is made' 'missing' (Get-Facts $dial)
    Expect 'no note is left' $false (Test-Path -LiteralPath $notes)
    Expect 'the service of the driver was left alone' $on (Get-Facts $driver)
}

$refusal = Get-Refusal $env:CI $env:GITHUB_ACTIONS $env:RUNNER_ENVIRONMENT
if ($refusal) { throw "refused: $refusal" }

$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).ProviderPath
$Setup = (Resolve-Path -LiteralPath $Setup).ProviderPath
$TooOld = (Resolve-Path -LiteralPath $TooOld).ProviderPath
if ((Split-Path -Leaf $Setup) -notmatch '^odial-(.+)-x86_64-windows-setup\.exe$') {
    throw "$Setup has another name"
}
$version = $Matches[1]
$work = Join-Path $root 'target\installer-check'
if (Test-Path -LiteralPath $work) { Remove-Item -Recurse -Force -LiteralPath $work }
New-Item -ItemType Directory $work | Out-Null

# A service that does nothing, and with "stubborn" does not stop. With "wait", a program that does
# nothing.
$standIn = Join-Path $env:ProgramData 'odial-check-stand-in.exe'
Add-Type -OutputType ConsoleApplication -OutputAssembly $standIn `
    -ReferencedAssemblies System.ServiceProcess -TypeDefinition @'
public class StandIn : System.ServiceProcess.ServiceBase {
    public static void Main(string[] arguments) {
        if (arguments[0] == "wait") {
            System.Threading.Thread.Sleep(600000);
        } else {
            Run(new StandIn { ServiceName = arguments[0], CanStop = arguments.Length < 2 });
        }
    }
}
'@
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Token {
    [DllImport("advapi32.dll", SetLastError = true)]
    static extern bool GetTokenInformation(IntPtr token, int kind, out int value, int length, out int needed);
    // 1: there is only one kind of rights, 2: all of them, by a prompt, 3: reduced
    public static int Elevation() {
        int value, needed;
        IntPtr token = System.Security.Principal.WindowsIdentity.GetCurrent().Token;
        if (!GetTokenInformation(token, 18, out value, 4, out needed)) {
            throw new System.ComponentModel.Win32Exception();
        }
        return value;
    }
}
'@

# An ordinary user. The password is only used here and never shown.
$secret = ConvertTo-SecureString ('aA1!' + [guid]::NewGuid()) -AsPlainText -Force
$user = 'odial-check'
New-LocalUser -Name $user -Password $secret -PasswordNeverExpires | Out-Null
Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $user
$credential = New-Object Management.Automation.PSCredential("$env:COMPUTERNAME\$user", $secret)
$shared = Join-Path $env:PUBLIC 'odial-check'
New-Item -ItemType Directory $shared | Out-Null
icacls.exe $shared /grant "${user}:(OI)(CI)M" | Out-Null

foreach ($part in 'TooOld', 'First', 'Rights', 'Programs', 'Update', 'UpdateWithoutStart',
    'Uninstall', 'AsusDial') {
    Write-Output "== $part"
    & "Test-$part"
}
Write-Output 'The installer does what it should.'
