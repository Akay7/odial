; The installer of odial for Windows. build-installer.ps1 calls the compiler of Inno Setup with
; the version, the folder of the programs and the file with the notices of the libraries. The
; reasons are in the design of the OpenSpec change `install-on-windows`.

#ifndef Version
  #error Use build-installer.ps1
#endif
; Windows 11 24H2. Older ones would open an empty terminal at every sign-in. Only the check of the
; installer uses another one.
#ifndef Minimum
  #define Minimum "10.0.26100"
#endif
#define Root AddBackslash(SourcePath) + "..\.."

[Setup]
; Never changes, or an update would become a second odial.
AppId={{41434A15-BD4E-433A-A7B7-D8AB832A4D91}
AppName=odial
AppVersion={#Version}
AppVerName=odial {#Version}
AppPublisher=odial
AppPublisherURL=https://github.com/Akay7/odial
AppSupportURL=https://github.com/Akay7/odial/issues
AppUpdatesURL=https://github.com/Akay7/odial/releases
VersionInfoVersion={#Version}
MinVersion={#Minimum}
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
; The programs themselves run without these rights.
PrivilegesRequired=admin
; Every user may write into other folders, and could change what the others run.
DefaultDirName={autopf}\odial
DisableDirPage=yes
DisableProgramGroupPage=yes
; Setup would not bring replaced files back.
AllowCancelDuringInstall=no
; Windows cannot do that for other accounts, see EndWhatRuns.
CloseApplications=no
RestartIfNeededByRun=no
SetupMutex=odial-setup,Global\odial-setup
SetupLogging=yes
UninstallLogging=yes
UninstallDisplayName=odial
UninstallDisplayIcon={app}\odial-settings.exe
SetupIconFile={#Root}\dist\odial.ico
WizardStyle=modern dynamic
Compression=lzma2/max
SolidCompression=yes

[Messages]
WinVersionTooLowError=odial needs Windows 11 24H2 or newer.
WizardSelectTasks=The dial of ASUS
SelectTasksDesc=Only one program can react to the dial on the touchpad.
SelectTasksLabel2=Setup has found the dial of ASUS. odial waits as long as that is switched on.%n%nThis only concerns the service "ASUS Dial Service". The touchpad works as before, and uninstalling odial switches the dial of ASUS on again.
FinishedLabel=odial is installed. Swipe from the icon in the corner of the touchpad a little towards its centre to switch the dial on.%n%n"odial settings" in the Start menu gives each app its own dial menu.
ConfirmUninstall=Remove %1 from this computer? The dial menus of each account are kept.

[Tasks]
Name: "asusdial"; Description: "Switch off the dial of ASUS"; Check: OfferAsusDial

[Files]
; A new one also needs an entry in test-installer.ps1.
Source: "{#Programs}\odial.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Programs}\odial-display.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Programs}\odial-settings.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\config\default-windows.toml"; DestDir: "{app}"; DestName: "default.toml"; Flags: ignoreversion
Source: "{#Root}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Notices}"; DestDir: "{app}"; DestName: "THIRD-PARTY.txt"; Flags: ignoreversion
Source: "{#Root}\LICENSES\Apache-2.0.txt"; DestDir: "{app}\LICENSES"; Flags: ignoreversion
Source: "{#Root}\LICENSES\GPL-3.0-or-later.txt"; DestDir: "{app}\LICENSES"; Flags: ignoreversion
; Of the icons that are built into odial-display
Source: "{#Root}\display\icons\LICENSE"; DestDir: "{app}\LICENSES"; DestName: "Fluent-icons-MIT.txt"; Flags: ignoreversion

[Icons]
Name: "{commonprograms}\odial settings"; Filename: "{app}\odial-settings.exe"; Comment: "Sets up the dial menu of each app"

[Registry]
; Windows starts it for every account that signs in, with ordinary rights.
Root: HKLM64; Subkey: "SOFTWARE\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "odial"; ValueData: """{app}\odial.exe"" --autostart"; Flags: uninsdeletevalue

[Code]
const
  AsusService = 'ASUSDialService';
  AsusKey = 'SYSTEM\CurrentControlSet\Services\ASUSDialService';
  // The app that shows the dial of ASUS on the screen.
  AsusPackage = 'B9ECED6F.ASUSDialASUSControlPanel_';
  // What to bring back when odial is removed. Not in [Registry], so that nothing else deletes it.
  NoteKey = 'SOFTWARE\odial\AsusDial';
  // Windows keeps here what an administrator has switched off among the startup apps.
  ApprovedKey = 'SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
  Disabled = 4;
  Pause = 250;

type
  TProgram = record
    Number: Integer;
    Session: Integer;
    Name: String;
    Path: String;
  end;
  TPrograms = array of TProgram;

var
  IsFirst: Boolean;
  // Whether odial ran for the user of Setup.
  RanBefore: Boolean;
  // Whether Setup has ended it, and not started it again.
  IsStopped: Boolean;
  // Whether files are being replaced. If Setup ends then, not all of them belong together.
  IsCopying: Boolean;
  // For the last page.
  Remarks: String;

function GetCurrentProcessId: DWORD;
  external 'GetCurrentProcessId@kernel32.dll stdcall';
function ProcessIdToSessionId(Number: DWORD; var Session: DWORD): BOOL;
  external 'ProcessIdToSessionId@kernel32.dll stdcall';

procedure Remark(const Text: String);
begin
  Log(Text);
  Remarks := Remarks + #13#10#13#10 + Text;
end;

// Runs a program of Windows. The result is its status, or -1 if it did not start.
function Run(const Name, Parameters: String): Integer;
begin
  // Not the 32-bit one, which Exec takes in this 32-bit Setup since version 7 of Inno Setup.
  if not ExecWithNativeSysDir(ExpandConstant('{sys}\') + Name, Parameters, '', SW_HIDE, ewWaitUntilTerminated, Result) then
    Result := -1;
  Log(Format('%s %s: %d', [Name, Parameters, Result]));
end;

// Asks Windows. Raises an exception if that does not work.
function Ask(const Question: String): Variant;
var
  Locator, Computer: Variant;
begin
  Locator := CreateOleObject('WbemScripting.SWbemLocator');
  Computer := Locator.ConnectServer('.', 'root\CIMV2');
  Result := Computer.ExecQuery(Question);
end;

// The programs that run with one of these names, in all accounts.
function FindPrograms(const Condition: String): TPrograms;
var
  Items, Item: Variant;
  I, Count: Integer;
begin
  Items := Ask('SELECT ProcessId, SessionId, Name, ExecutablePath FROM Win32_Process WHERE ' + Condition);
  Count := 0;
  SetArrayLength(Result, Items.Count);
  for I := 0 to Items.Count - 1 do begin
    Item := Items.ItemIndex(I);
    if not VarIsNull(Item.ExecutablePath) then begin
      Result[Count].Number := Item.ProcessId;
      Result[Count].Session := Item.SessionId;
      Result[Count].Name := Item.Name;
      Result[Count].Path := Item.ExecutablePath;
      Count := Count + 1;
    end;
  end;
  SetArrayLength(Result, Count);
end;

procedure Add(var Programs: TPrograms; const One: TProgram);
begin
  SetArrayLength(Programs, GetArrayLength(Programs) + 1);
  Programs[GetArrayLength(Programs) - 1] := One;
end;

// The programs of odial that run from the folder of this installation. One that somebody has built
// is elsewhere, and stays alone.
function InstalledPrograms: TPrograms;
var
  Found: TPrograms;
  I: Integer;
begin
  SetArrayLength(Result, 0);
  Found := FindPrograms('Name = ''odial.exe'' OR Name = ''odial-display.exe'' OR Name = ''odial-settings.exe''');
  for I := 0 to GetArrayLength(Found) - 1 do
    if CompareText(Found[I].Path, ExpandConstant('{app}\') + Found[I].Name) = 0 then
      Add(Result, Found[I]);
end;

function OwnSession: Integer;
var
  Session: DWORD;
begin
  Session := 0;
  ProcessIdToSessionId(GetCurrentProcessId, Session);
  Result := Session;
end;

// Those with this name, either in the session of this user or in all others.
function OnlyNamed(const Programs: TPrograms; const Name: String; IsOwn: Boolean): TPrograms;
var
  I: Integer;
begin
  SetArrayLength(Result, 0);
  for I := 0 to GetArrayLength(Programs) - 1 do
    if (CompareText(Programs[I].Name, Name) = 0) and ((Programs[I].Session = OwnSession) = IsOwn) then
      Add(Result, Programs[I]);
end;

function IsRunning(const Name: String; IsOwn: Boolean): Boolean;
begin
  Result := GetArrayLength(OnlyNamed(InstalledPrograms, Name, IsOwn)) > 0;
end;

// By force, or like a click on the cross of a window. taskkill may also end programs of others.
procedure EndThem(const Programs: TPrograms; ByForce: Boolean);
var
  Parameters: String;
  I: Integer;
begin
  if GetArrayLength(Programs) = 0 then
    exit;
  Parameters := '';
  if ByForce then
    Parameters := '/F';
  for I := 0 to GetArrayLength(Programs) - 1 do begin
    Log(Format('ending %s, session %d', [Programs[I].Path, Programs[I].Session]));
    Parameters := Parameters + ' /PID ' + IntToStr(Programs[I].Number);
  end;
  Run('taskkill.exe', Trim(Parameters));
end;

// Closes the settings window. The user can keep it, and the result is False then.
function CloseSettings(IsUnattended: Boolean): Boolean;
var
  Limit, Waited: Integer;
begin
  Result := True;
  Limit := 3000;
  if IsUnattended then
    Limit := 10000;
  while IsRunning('odial-settings.exe', True) do begin
    EndThem(OnlyNamed(InstalledPrograms, 'odial-settings.exe', True), False);
    Waited := 0;
    while (Waited < Limit) and IsRunning('odial-settings.exe', True) do begin
      Sleep(Pause);
      Waited := Waited + Pause;
    end;
    // Once more, because it can have closed just now.
    if IsRunning('odial-settings.exe', True) then begin
      // Then it is ended with the others.
      if IsUnattended then
        break;
      if SuppressibleMsgBox('The window "odial settings" is still open. It may have a question about changes that are not saved.' + #13#10#13#10 +
        'Answer it, then choose Retry.', mbConfirmation, MB_RETRYCANCEL, IDCANCEL) = IDCANCEL then begin
        Result := False;
        exit;
      end;
    end;
  end;
  if not IsUnattended and IsRunning('odial-settings.exe', False) then
    Result := SuppressibleMsgBox('The window "odial settings" is open in another account. Changes there that are not saved get lost.',
      mbConfirmation, MB_OKCANCEL, IDOK) = IDOK;
end;

// Starts odial as the user who has started Setup, not as the administrator. If it ran before, it
// goes on also for a user who does not want it at sign-in: that is about the next time.
procedure StartOdial;
var
  Status: Integer;
  Option: String;
begin
  IsStopped := False;
  Option := '--autostart';
  if RanBefore then
    Option := '--session';
  try
    if not ExecAsOriginalUser(ExpandConstant('{app}\odial.exe'), Option, '', SW_HIDE, ewNoWait, Status) then
      Log('odial was not started: ' + SysErrorMessage(Status));
  except
    Log('odial was not started: ' + GetExceptionMessage);
  end;
end;

// This also switches the light and the dial off, but only reaches the programs of this user.
procedure StopOdial(IsUninstalling: Boolean);
var
  Status: Integer;
begin
  Status := -1;
  if IsUninstalling then
    Exec(ExpandConstant('{app}\odial.exe'), '--stop', '', SW_HIDE, ewWaitUntilTerminated, Status)
  else
    ExecAsOriginalUser(ExpandConstant('{app}\odial.exe'), '--stop', '', SW_HIDE, ewWaitUntilTerminated, Status);
  Log(Format('odial --stop: %d', [Status]));
end;

// Ends all programs of odial, so that their files can be replaced or deleted. The result says why
// that is not possible. Raises an exception if Windows does not say what runs.
function EndWhatRuns(IsUninstalling, IsUnattended: Boolean): String;
var
  Left: TPrograms;
  Waited: Integer;
begin
  Result := '';
  RanBefore := IsRunning('odial.exe', True);
  // First, because this is where the user can still change their mind.
  if not CloseSettings(IsUnattended) then begin
    Result := 'Nothing was changed, because the window "odial settings" is still open. Close it and try again.';
    exit;
  end;
  // Again, because saving in that window starts odial.
  RanBefore := RanBefore or IsRunning('odial.exe', True);
  if IsRunning('odial.exe', True) or IsRunning('odial-display.exe', True) then begin
    IsStopped := RanBefore;
    StopOdial(IsUninstalling);
  end;
  // All in one go, because `odial --session` starts again after some seconds what has ended.
  Waited := 0;
  Left := InstalledPrograms;
  while (GetArrayLength(Left) > 0) and (Waited < 10000) do begin
    EndThem(Left, True);
    Sleep(Pause);
    Waited := Waited + Pause;
    Left := InstalledPrograms;
  end;
  if GetArrayLength(Left) > 0 then
    Result := Format('%s does not end. Restart the computer, then try again.', [Left[0].Name]);
end;

// Before anything is installed. Also for the first time, because Setup asks Windows the same
// things later, when it is too late to stop.
function EndForSetup(IsUnattended: Boolean): String;
begin
  try
    Result := EndWhatRuns(False, IsUnattended);
  except
    Result := 'odial was not installed, because Windows does not say which programs run: ' + GetExceptionMessage;
  end;
  if (Result <> '') and IsStopped then
    StartOdial;
end;

// Before anything is removed. It only stops if the user can do something about it. Otherwise odial
// could never be removed, and the dial of ASUS would stay switched off.
function EndForUninstalling(IsUnattended: Boolean): String;
var
  Problem: String;
begin
  try
    Result := EndWhatRuns(True, IsUnattended);
  except
    Result := '';
    Problem := 'Windows does not say which programs run (' + GetExceptionMessage + '). If a program of odial still runs, its file stays in ' +
      ExpandConstant('{app}') + '. Delete that folder after the next restart.';
    Log(Problem);
    StopOdial(True);
    if not IsUnattended then
      SuppressibleMsgBox(Problem, mbInformation, MB_OK, IDOK);
  end;
end;

// The dial of ASUS

// What Windows says about its service, such as Running or Stopped. Empty if it does not know.
function AsusState: String;
var
  Items: Variant;
begin
  Result := '';
  try
    Items := Ask('SELECT State FROM Win32_Service WHERE Name = ''' + AsusService + '''');
    if Items.Count > 0 then
      Result := Items.ItemIndex(0).State;
  except
    Log('no answer about the service of ASUS: ' + GetExceptionMessage);
  end;
end;

// Whether somebody has written the name of the offer after /TASKS or /MERGETASKS.
function IsAskedFor: Boolean;
var
  Names: String;
begin
  Names := ',' + ExpandConstant('{param:TASKS|}') + ',' + ExpandConstant('{param:MERGETASKS|}') + ',';
  StringChangeEx(Names, ' ', '', True);
  StringChangeEx(Names, '*', '', True);
  Result := Pos(',asusdial,', Lowercase(Names)) > 0;
end;

// Not without a window: a task that is selected at the start would be accepted by nobody.
function OfferAsusDial: Boolean;
var
  Start: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64, AsusKey, 'Start', Start)
    and (not WizardSilent or IsAskedFor)
    and ((Start <> Disabled) or (AsusState = 'Running'));
end;

function HasNote: Boolean;
var
  Running: Cardinal;
begin
  // It is written last.
  Result := RegQueryDWordValue(HKLM64, NoteKey, 'Running', Running);
end;

procedure DeleteNote;
begin
  RegDeleteKeyIncludingSubkeys(HKLM64, NoteKey);
  RegDeleteKeyIfEmpty(HKLM64, 'SOFTWARE\odial');
end;

// How the service was before odial. An older note stays: it is from the time before the first one.
function WriteNote: Boolean;
var
  Start, Delayed, Running: Cardinal;
  State: String;
begin
  Result := HasNote;
  if Result or not RegQueryDWordValue(HKLM64, AsusKey, 'Start', Start) then
    exit;
  // Without it, nobody would know later whether to start the service again.
  State := AsusState;
  if State = '' then
    exit;
  if not RegQueryDWordValue(HKLM64, AsusKey, 'DelayedAutostart', Delayed) then
    Delayed := 0;
  Running := 1;
  if State = 'Stopped' then
    Running := 0;
  Result := RegWriteDWordValue(HKLM64, NoteKey, 'Start', Start)
    and RegWriteDWordValue(HKLM64, NoteKey, 'DelayedAutostart', Delayed)
    and RegWriteDWordValue(HKLM64, NoteKey, 'Running', Running);
end;

function IsOfAsus(const Path: String): Boolean;
var
  Folder: String;
begin
  Folder := Lowercase(ExpandConstant('{commonpf}\'));
  Result := (Pos(Folder + 'asus\', Lowercase(Path)) = 1)
    or (Pos(Folder + 'windowsapps\' + Lowercase(AsusPackage), Lowercase(Path)) = 1);
end;

// What the service has started, and what shows the dial. They can stay when it ends.
procedure EndAsusPrograms;
var
  Found, Programs: TPrograms;
  I: Integer;
begin
  try
    SetArrayLength(Programs, 0);
    Found := FindPrograms('Name = ''AsusDialAgent.exe'' OR Name = ''AsusDial.exe''');
    for I := 0 to GetArrayLength(Found) - 1 do
      if IsOfAsus(Found[I].Path) then
        Add(Programs, Found[I]);
    EndThem(Programs, True);
  except
    Log('cannot look for programs of ASUS: ' + GetExceptionMessage);
  end;
end;

procedure SwitchAsusDialOff;
var
  HadNote: Boolean;
  Waited: Integer;
begin
  HadNote := HasNote;
  if not WriteNote then begin
    Remark('The dial of ASUS is still on, because Setup cannot note how to switch it on again.');
    exit;
  end;
  // In this order, so that nothing can start it in between.
  if Run('sc.exe', 'config ' + AsusService + ' start= disabled') <> 0 then begin
    if not HadNote then
      DeleteNote;
    Remark('The dial of ASUS is still on, because Windows does not let Setup change its service. odial waits until it is off.');
    exit;
  end;
  // It says so if it does not run, which is fine.
  Run('sc.exe', 'stop ' + AsusService);
  Waited := 0;
  while (AsusState <> 'Stopped') and (Waited < 30000) do begin
    Sleep(Pause);
    Waited := Waited + Pause;
  end;
  if Waited >= 30000 then
    Remark('The dial of ASUS does not end now. It is off after the next restart, and odial waits until then.');
  EndAsusPrograms;
end;

// While odial is removed. If it fails, the note stays.
procedure SwitchAsusDialOn;
var
  Now, Start, Delayed, Running: Cardinal;
  Kind, Problem: String;
  Status: Integer;
begin
  if not HasNote then
    exit;
  if not RegKeyExists(HKLM64, AsusKey) then begin
    Log('the software of ASUS was removed meanwhile');
    DeleteNote;
    exit;
  end;
  // Whoever has changed that later wants it so, such as an update of ASUS.
  if RegQueryDWordValue(HKLM64, AsusKey, 'Start', Now) and (Now <> Disabled) then begin
    Log('the dial of ASUS was switched on meanwhile, and stays as it is');
    DeleteNote;
    exit;
  end;
  RegQueryDWordValue(HKLM64, NoteKey, 'Running', Running);
  if not RegQueryDWordValue(HKLM64, NoteKey, 'DelayedAutostart', Delayed) then
    Delayed := 0;
  if not RegQueryDWordValue(HKLM64, NoteKey, 'Start', Start) then
    Start := 2;
  case Start of
    3: Kind := 'demand';
    Disabled: Kind := 'disabled';
  else
    if Delayed <> 0 then
      Kind := 'delayed-auto'
    else
      Kind := 'auto';
  end;
  Status := Run('sc.exe', 'config ' + AsusService + ' start= ' + Kind);
  if (Status = 0) and (Running <> 0) and (Start <> Disabled) then begin
    Status := Run('sc.exe', 'start ' + AsusService);
    // It already runs.
    if Status = 1056 then
      Status := 0;
  end;
  if Status = 0 then
    DeleteNote
  else begin
    // Both lines, because Windows does not start a service that is disabled.
    Problem := 'The dial of ASUS could not be switched on again. To do that, open PowerShell as administrator and type these two lines:' + #13#10#13#10 +
      'Set-Service ' + AsusService + ' -StartupType Automatic' + #13#10 +
      'Start-Service ' + AsusService;
    Log(Problem);
    if not UninstallSilent then
      SuppressibleMsgBox(Problem, mbError, MB_OK, IDOK);
  end;
end;

// What Setup calls

// Not every folder is as safe as Program Files. The window does not ask for one, but /DIR= works.
function IsSafe(const Folder: String): Boolean;
var
  Safe: String;
begin
  Safe := ExpandConstant('{commonpf}\');
  Result := (Length(Folder) > Length(Safe)) and (CompareText(Copy(Folder, 1, Length(Safe)), Safe) = 0);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  // Without steps to the folder above in it
  if not IsSafe(ExpandFileName(ExpandConstant('{app}'))) then begin
    Result := 'odial can only be installed in ' + ExpandConstant('{commonpf}') + '. In another folder, every user could change its programs.';
    exit;
  end;
  IsFirst := not FileExists(ExpandConstant('{app}\odial.exe'));
  Result := EndForSetup(WizardSilent);
end;

// Whether odial stays there for a second, within three.
function HasStarted: Boolean;
var
  Waited, Seen: Integer;
begin
  Waited := 0;
  Seen := 0;
  try
    while (Waited < 3000) and (Seen < 4) do begin
      Sleep(Pause);
      Waited := Waited + Pause;
      if IsRunning('odial.exe', True) then
        Seen := Seen + 1
      else
        Seen := 0;
    end;
  except
    Log('cannot look for odial: ' + GetExceptionMessage);
  end;
  Result := Seen >= 4;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  IsCopying := CurStep = ssInstall;
  if CurStep <> ssPostInstall then
    exit;
  if WizardIsTaskSelected('asusdial') then
    SwitchAsusDialOff;
  // Whoever has stopped odial does not want it now.
  if IsFirst or RanBefore then begin
    StartOdial;
    if not HasStarted then
      Remark('odial is not running now. It starts at the next sign-in, unless that is switched off.');
  end else
    Remark('odial did not run before, so Setup has not started it. It starts at the next sign-in, unless that is switched off.');
end;

// The last thing that Setup does, also if it could not replace a file. It has then taken back
// what it added, such as the start at sign-in, but replaced files stay replaced.
procedure DeinitializeSetup;
var
  Problem: String;
begin
  if IsStopped then
    StartOdial;
  if IsCopying then begin
    Problem := 'odial is not completely installed, and its programs may not fit together. Open Setup again.';
    Log(Problem);
    if not WizardSilent then
      SuppressibleMsgBox(Problem, mbError, MB_OK, IDOK);
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID = wpFinished) and (Remarks <> '') then begin
    WizardForm.FinishedLabel.Caption := WizardForm.FinishedLabel.Caption + Remarks;
    WizardForm.FinishedLabel.AdjustHeight;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Problem: String;
begin
  case CurUninstallStep of
    // After the user has agreed, and before anything is deleted.
    usAppMutexCheck: begin
      Problem := EndForUninstalling(UninstallSilent);
      if Problem <> '' then begin
        Log(Problem);
        if not UninstallSilent then
          SuppressibleMsgBox(Problem, mbError, MB_OK, IDOK);
        Abort;
      end;
    end;
    usUninstall:
      SwitchAsusDialOn;
    usPostUninstall:
      // Otherwise it would count for an odial that is installed later.
      RegDeleteValue(HKLM64, ApprovedKey, 'odial');
  end;
end;
