# Design

## Context

See proposal.md for the reasons and the specs for the behaviour. This stage comes last. It uses from the others:

| Stage | What |
|---|---|
| 2, 5 | `config/default-windows.toml`; `display/icons/LICENSE` for the icons, which are built into `odial-display` |
| 3 | odial waits while a service of the ASUS dial runs, and goes on by itself when it stops |
| 4 | `odial --session` runs odial and the display. `odial --stop` ends all three and only returns when their files can be replaced, or after ten seconds. It reaches only the same user in the same session, and leaves the settings window alone |
| 4 | `build.rs` in each crate, which builds in `dist/windows.manifest`. It needs Windows 11 24H2 (build 26100): an older one would show an empty terminal at sign-in |
| 6 | The settings window asks before it closes with changes that are not saved. Saving starts `odial --session` if odial does not run |

### Seen on the PX13 (Windows 11, ordinary user, 2026-12-26)

Only looked at, nothing was changed.

| What | Result |
|---|---|
| `ASUSDialService` | `C:\Program Files\ASUS\ASUS Dial Control Panel Toolkit\AsusDialService.exe`. Automatic, not delayed, can be stopped. If its process is killed, Windows starts it again |
| `AsusDialPadService` | In the driver store, beside the filter driver, so an update of that driver can switch it on again. Automatic, not delayed, can be stopped |
| `AsusDialAgent.exe` | In the folder of `ASUSDialService` and started by it, but in the session of the user |
| `AsusDial.exe` | Part of the Store app `B9ECED6F.ASUSDialASUSControlPanel`, runs as the user. The app has no start at sign-in of its own, so something of ASUS starts it |
| Startup apps | For programs in the `Run` key of all accounts, Windows keeps "switched off" in `HKLM\…\Explorer\StartupApproved\Run`. Only administrators may write there, and it counts for all accounts. On the PX13, Windows did not ask when the owner, who is an administrator, switched odial on under Startup Apps: with the usual settings, its own programs get these rights without a prompt. In an account without them, Windows asks for the password of an administrator |
| Python | `python3` is only the link to the Store |
| After the owner had stopped `ASUSDialService`, same day | `AsusDialAgent.exe` was gone. **`AsusDial.exe` still ran**, in the session of the user, and so did `AsusDialPadService`. So decision 6 does need its step 4 |
| After uninstalling, on 27 December 2026 | The service ran again at once, `AsusDialAgent.exe` two seconds later and `AsusDial.exe` after six, without signing in again. The dial of ASUS appeared when the owner swiped |
| Setup 0.5.0 in a second account without administrator rights, while the first one was still signed in | After the password of an administrator, Setup warned about the window that was open in the first account, ended odial there, and started the new one in the second account. In the first account, odial is missing until the next sign-in, as decision 5 says |
| Closing a minimised settings window by Setup | It comes back and asks about changes, as when it is open. Without changes it closes |
| The prompt for administrators | The user belongs to the administrators and has a limited token (`TokenElevationTypeLimited`), so the prompt is on |

### Found in the documentation and source of Inno Setup 6.7.4

- `runasoriginaluser` and `ExecAsOriginalUser` start a program as the user who started Setup, before the prompt for an administrator. That is right even if somebody else typed their password. They have no effect if Setup itself was started as administrator, and do not exist while uninstalling.
- `PrepareToInstall` runs before Setup looks for files in use. A text that it returns stops Setup with status 7 before anything is changed. A Windows that is too old gives status 1.
- `[Run]` comes before `CurStepChanged(ssPostInstall)`.
- An unattended installation carries out selected tasks like any other. So an offer that is selected by default would be accepted by nobody.
- Uninstalling never closes programs. Its status comes shortly before the last file is gone.
- Setup asks Windows' Restart Manager to close programs. That does not work for programs in the session of another account.

### Seen on GitHub

- GitHub's computers (`windows-2025`, on 26 December 2026) have no prompt for an administrator: everything there runs with these rights, in a session with a desktop. Programs with a window start there, also as another user, so the display and the settings window are part of the check. odial refusing an administrator's rights cannot be seen there, only on a laptop.
- `odial.iss` did everything there that the parts of decision 8 check. Seven Setups that lacked one thing each were noticed by the part for it.

### Not known yet

| Question | What it decides | Found out by |
|---|---|---|
| Does `AsusDial.exe` still react to the dial without its service? Setup ends it, but whoever switches the service off by the commands in the README does not | Nothing any more: the README says "sign out and in again" there, in case it does | Not tried |

## Goals / Non-Goals

**Goals:** the installer that is published is the very file that GitHub has checked. Setup only replaces files when nothing of odial runs any more, and says so if not all of them could be replaced. What was changed for ASUS can always be undone.

**Non-Goals:** a signature, winget, the Microsoft Store, updates by itself, Windows on ARM, other languages than English. A new `PATH`: the README names the full path of `odial.exe`.

## Decisions

### 1. Inno Setup, with a fixed version

One script, `packaging/windows/odial.iss`, for a normal window as Windows users know it. It is free for this use. WiX (MSI) needs more parts for the same, and starting a program as the ordinary user is harder there.

GitHub's Windows images have Inno Setup 6.7.1, but that changes with the image. `packaging/windows/inno-setup.ps1` downloads version 7.1.1 from the project's GitHub release and compares it with a SHA-256 in the script before it runs it:

```
https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe
8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0
```

The trial on the laptop was done with 6.7.4. The change to the newest version came before the first release, so that no user has to update from one to the other. Setup itself stays a 32-bit program, which is the default of both versions; the programs that it installs are for 64 bits. In such a Setup, `Exec` now starts the 32-bit `taskkill.exe` and `sc.exe` for `{sys}`. They do the same, but `ExecWithNativeSysDir` starts those that were tried. Nothing else in `odial.iss` was removed or got another meaning, and it compiles without warnings. The lines in the log of Setup still have the local time; only the dates of files in it are in UTC.

It installs into `target/inno-setup` with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /DIR=`, so no administrator is needed.

### 2. Building

`packaging/windows/build-installer.ps1` does everything, on GitHub and elsewhere:

1. It builds the three programs one by one, as for Linux, with `--release --locked --target x86_64-pc-windows-msvc` and `RUSTFLAGS=-C target-feature=+crt-static`. Without that, Rust's programs need `VCRUNTIME140.dll`, which is not part of Windows. It then fails if a program still names that file. GitHub's computers have it, so no test there would notice. The flag must not go into `.cargo/config.toml`: `packaging/sources.sh` makes that folder itself.
2. It writes `THIRD-PARTY.txt` with `packaging/notices.py`, by `Start-Process -RedirectStandardOutput`, because `>` in Windows PowerShell changes the encoding. With `cmd /c`, the quotes that a path with a space needs did not arrive.
3. It calls `ISCC` with the version from `cargo metadata`. The result is `target/installer/odial-<version>-x86_64-windows-setup.exe`, with a `.sha256` like the archive for Linux. A second one, `target/installer-too-old/too-old-setup.exe`, asks for a Windows that does not exist, for the check.

`-Iscc` and `-Python` say where the two tools are. So both can be portable: the package `Tools.InnoSetup` of NuGet and the "embeddable" Python only have to be unpacked. That is how it was tried on the laptop, with Inno Setup 6.7.3.

All scripts only use ASCII and run in Windows PowerShell 5.1, which every Windows has.

### 3. What is installed

```
[Setup]
AppId={{…}                      ; a new GUID that never changes again
MinVersion={#Minimum}           ; 10.0.26100, another one only for the check
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
PrivilegesRequired=admin
DefaultDirName={autopf}\odial
DisableDirPage=yes
DisableProgramGroupPage=yes
AllowCancelDuringInstall=no
CloseApplications=no            ; decision 5 does it
SetupMutex=odial-setup,Global\odial-setup
```

- **Files** in `C:\Program Files\odial`, all with `ignoreversion`: the three programs, `default.toml` (from `config/default-windows.toml`), and `LICENSE`, `THIRD-PARTY.txt` and `LICENSES` with `Apache-2.0.txt`, `GPL-3.0-or-later.txt` and `Fluent-icons-MIT.txt`. No `OFL-1.1.txt`: the font Cantarell comes with a library that is only used for Wayland.
- **The folder** cannot be chosen in the window. It gets its access rights from `Program Files`. A folder such as `C:\odial` could be changed by every user. `/DIR=` still works, so `PrepareToInstall` refuses everything that is not below `Program Files`, with status 7.
- **`[Icons]`**: `{commonprograms}\odial settings`, without a folder of its own.
- **`[Registry]`**: decision 4, with `uninsdeletevalue`. Uninstalling also deletes what Windows keeps for it under `StartupApproved`. Otherwise an odial that is installed later would stay switched off without a reason that anybody sees.
- **Cancelling** is not possible while files are copied, because Inno Setup does not bring replaced files back. It can still fail there, for example if another program has a file open. Then it takes back what it has added, also the start at sign-in, and what was replaced stays replaced. So `DeinitializeSetup` starts odial again if it ran before, and says that Setup has to be opened once more. A user can also choose to skip a file, against the advice in that window.
- **`WinVersionTooLowError`** says "odial needs Windows 11 24H2 or newer".

**Version information and icon.** The startup apps and the Task Manager take the name of a program from its version information, and Explorer its icon. The programs have neither. Each `build.rs` adds both with the crate `winresource`, only for Windows. They share `packaging/windows/resources.rs`, which also builds in the manifest of stage 4. odial has no icon yet, because on Linux it uses one of the desktop. Two drawings are made for it, flat and without shading, as the owner wants it: `dist/odial.svg` has the dial at the top left of a touchpad, and `dist/odial-small.svg` the dial alone, for sizes up to 64 pixels, where it would be too small on a touchpad. The dial looks like odial's own on the screen while a value is turned, in dark grey and blue. In small sizes it has a light edge, so that it can be seen on a dark taskbar. `display/examples/icon.rs` turns both into `dist/odial.ico` with `resvg`, which the display uses already.

### 4. Start at sign-in

The value `odial` in `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` is `"C:\Program Files\odial\odial.exe" --autostart`. Windows starts it for every account that signs in, with ordinary rights, and lists it among the startup apps.

The original plan was to start `odial --session` there and said that every user can switch it off under the startup apps. That is wrong, see the table above: only an administrator can, and only for all. So `odial` gets one more option:

| Call | What it does |
|---|---|
| `--autostart off` | Writes an empty file `autostart-off` into `files`' folder for state |
| `--autostart on` | Deletes it |
| `--autostart` | Ends with status 0 and says why if that file is there, otherwise the same as `--session` |

`--session` does not look at the file, because the settings window uses it to start odial when the user saves. That shall also work for somebody who does not want it at every sign-in. Like the others, the option exists only on Windows and excludes all other options. On Linux, `systemctl --user mask` serves the same purpose.

**The switch in the settings window** is on the page of the dial, "Start odial when I sign in", and saved at once like everything there. It uses the same `Choice` as the command. It is only there if the value `odial` in `Run` ends with `--autostart` and Windows has not noted under `StartupApproved` that it is off (an odd first byte, which Microsoft does not document). Both can be read without rights. Otherwise a self-built odial would promise a start that never happens. The window looks again whenever it gets the focus. On Linux nothing ever tells the window about a start, so it shows none.

Alternatives: an entry in the `Run` key of each user would show the switch to everybody. But a new account would not have it, and uninstalling could not remove it from accounts that are not signed in. Task Scheduler does not show its tasks among the startup apps, and ordinary users cannot change those for all accounts.

**Not with an administrator's rights.** `--session`, and so also `--autostart`, refuses with status 2 if its token was elevated by the prompt (`TokenElevationType` is `TokenElevationTypeFull`) or if it runs in session 0, where services and tools for remote installation run. Otherwise a Setup that was started as administrator would start odial with these rights, and every command of the dial would have them. If Windows has the prompts switched off, there is no other token, and odial runs.

For the built-in administrator, the type is the same as for an ordinary user (`TokenElevationTypeDefault`), although it has all rights. That is right if this account has signed in itself. But if a user starts Setup as administrator with its password, odial would run with its rights at the desktop of the user. So `--session` also refuses if the desktop belongs to somebody else: `WTSEnumerateProcessesW` tells the user of the program that owns `GetShellWindow`, normally Explorer. An administrator gets this for all programs, an ordinary user only for their own. So if nothing is told, also because of an error, odial runs. Both sides are compared by their security identifiers and not by their names, which differ in form for accounts of Microsoft and of companies. That Windows tells the own user was tried on the laptop. The case with the other administrator was not: the account is switched off there, as usual.

The rule is a pure function. Tests of stage 4 start the real program on GitHub, where everything is elevated. They set `ODIAL_PIPES`, and then this rule does not apply.

### 5. Replacing and removing programs that run

`PrepareToInstall` does this, also for a first installation: it finds nothing then, but Setup knows that WMI answers before it changes anything. The same steps run in `CurUninstallStepChanged(usAppMutexCheck)`, which comes after the confirmation and can still stop with `Abort`.

1. **Look.** WMI (`WbemScripting.SWbemLocator`, `Win32_Process`) lists the processes with odial's three names whose `ExecutablePath` is in `{app}`, with their session. A program that somebody built themselves is in another folder and stays alone. Setup remembers whether odial ran, and looks again after the next step, because saving in the settings window starts odial.
2. **Settings window.** `taskkill /PID` without `/F` closes it like a click on its cross. It asks all windows of the program, also the hidden ones, so these have to ignore it: otherwise the window hears nothing more and hangs, as the trial has shown (`survive-closing-by-setup`). If it is still there after three seconds, it has a question for the user. Setup says so, with "Retry" and "Cancel". In the session of another account it cannot be closed kindly: Setup says that changes there get lost, with "OK" and "Cancel". Unattended, it is ended by force after ten seconds. This is the first step, so "Cancel" leaves everything as it was.
3. **odial and the display.** `odial --stop`, by `ExecAsOriginalUser`, or by `Exec` while uninstalling. That switches light and dial off properly.
4. **The rest.** `taskkill /F /PID` for everything that is still in the list, in one go: `--session` waits three seconds before it starts something again. This repeats until the list is empty, for ten seconds at most. Otherwise Setup names the program, starts odial again and stops.

**If WMI does not answer**, Setup starts odial again if it has stopped it, and ends with status 7. Uninstalling goes on: it calls `odial --stop`, says that files in use stay, and brings the dial of ASUS back, which needs no WMI. Otherwise odial could never be removed, and that dial would stay off.

Ending odial by force in the session of another account does no harm. Only one session is at the screen, and in all others the dial is off and the pointer free.

`taskkill` and not `Win32_Process.Terminate`, because it has the right to end programs of other users.

**Starting again**, in `CurStepChanged(ssPostInstall)`, after decision 6: `ExecAsOriginalUser` with `--autostart`, without waiting. Only for a first installation or if odial ran before, so that a user who has stopped it is left alone. If it ran before, with `--session` instead: `--autostart` does nothing if the user has switched the start off, but that is about the next sign-in, and until then odial would be missing after an update. The trial on the laptop has shown this. The other accounts start the new odial at their next sign-in; Setup cannot start programs for them.

After that, Setup looks for up to three seconds whether odial runs and stays for one. A single look could see one that is just about to refuse. If not, the last page says: "odial is not running now. It starts at the next sign-in, unless that is switched off." It also says so if odial did not run before, because the page tells how to switch the dial on.

Alternative: Setup's own way with the Restart Manager. It cannot end programs of other accounts, does not wait for the question of the settings window, and is not there while uninstalling. Renaming the running files would let other accounts go on with the old odial, but would leave files behind until a restart.

### 6. The dial of ASUS

Only `ASUSDialService` is switched off. `AsusDialPadService` belongs to the driver of the touchpad and stays, because odial goes along with the dial of that driver (`follow-windows-desktop`, decision 6). Settings of the driver are not changed.

A `[Tasks]` entry `asusdial`, selected, with `Check: OfferAsusDial`. The check is true if `ASUSDialService` exists and runs or is not disabled, and if Setup has a window or `/TASKS` or `/MERGETASKS` names `asusdial`. So nothing happens unattended without being asked for, and an update only offers it again if ASUS has switched something on. Setup remembers an earlier "no" by itself (`UsePreviousTasks`), but only until the next update without the offer, such as an unattended one: that one stores that there was nothing to choose. The offer is selected again after it.

If it is selected, `CurStepChanged(ssPostInstall)` does this before it starts odial:

1. Unless there is a note already: write `Start`, `DelayedAutostart` and `Running` below `HKLM\SOFTWARE\odial\AsusDial`. The first two are copied from the service's own key; the state comes from `Win32_Service`. If Windows does not tell it, the dial of ASUS stays on, and the last page says so. The note comes first, so that a crash cannot lose it.
2. `sc.exe config ASUSDialService start= disabled`, then `sc.exe stop ASUSDialService`. In this order nothing can start it in between. Status 1062 means that it did not run.
3. Wait up to 30 seconds until it is stopped. If it is not, the last page says that the ASUS dial is off after the next restart. Until then odial waits, as stage 3 does it.
4. End `AsusDialAgent.exe` and `AsusDial.exe` if they are still there, in all sessions. Only if their path is below `Program Files\ASUS\`, or in `WindowsApps` with the name of the package from the table. Task 4.1 tells whether this is needed.

Uninstalling reads the note after odial has ended, in `CurUninstallStepChanged(usUninstall)`: start type back (`auto`, `delayed-auto`, `demand` or `disabled`), `sc.exe start` if it ran and is not disabled, then delete the note. A service that does not exist any more is skipped, and so is one that is not disabled any more: whoever has changed it wants it so. If something fails, the note stays, and the uninstaller shows the two commands that switch the dial on again. Both are needed, because Windows does not start a disabled service. Unattended, they are only in the log. The status is 0 nevertheless: Inno Setup decides it when it deletes its own data, before the last steps, and only stopping would change it. Then odial would stay. The key is made by the code and not by `[Registry]`, so that nothing else deletes it.

Switching off is not a function of odial itself, because that never has the rights for it.

### 7. Notices and licences

`packaging/notices.py` already asks for the libraries of the system that it runs on, so it runs on Windows for the installer. Two things break there, and a third is missing:

- `run` reads the output of `cargo` in the encoding of Windows, although it is UTF-8. It gets `encoding="utf-8"`.
- `clipboard-win`, which `iced` uses on Windows, has no licence text in its package, also not in the newest version 5.5.1. Its repository has one (Boost). `packaging/missing-licences/clipboard-win.txt` holds it, with the address it is from. `notices.py` uses such a text only if the library has none, and fails if it has one meanwhile. The other libraries for Windows in `Cargo.lock` today have theirs. What the stages before add is checked by the script itself.
- `rust-standard-library.txt` says "on Linux". It is compared with `COPYRIGHT-library.html` of the Rust toolchain for Windows and covers both.

`tests/notices.rs` names libraries that only exist on Linux, so it gets a list for each system. On Windows it also says that `sctk-adwaita`, which has the font Cantarell, is not among them.

The programs keep their licences: `odial-settings` is under GPL 3 or later on Windows too, because of `winit`. Task 2.3 looks for libraries in the other two that are only under Apache-2.0.

### 8. The check

`packaging/windows/test-installer.ps1 -Setup … -TooOld …` changes the computer. It only runs with `CI=true`, `GITHUB_ACTIONS=true` and `RUNNER_ENVIRONMENT=github-hosted`, so also not on a computer of somebody that takes work from GitHub, and refuses if odial or a service of ASUS is already there. So it cannot hit the laptop by mistake.

| Part | How |
|---|---|
| Too old | The second Setup of `build-installer.ps1`, with `/DMinimum=10.0.65000`, ends with status 1 and leaves nothing |
| First installation, unattended | Status 0; exactly the expected files, so also no font; shortcut; `Run` value; entry among the installed apps with the version; name and version in the programs; services of ASUS as before. Before that, two folders outside of `Program Files` are refused |
| Rights | A local user made for this cannot write into the folder. odial does not run, because Setup was started as administrator there |
| Programs | As that user: `--version` of all three, `--check`, and `--session`, which keeps running |
| Update | While that user's odial runs, and with a changed file in the folder: the programs end, the file is replaced, and nothing asks for a restart. With a file that is held open: Setup fails and says so, and the next one repairs it |
| Update without the start | As the user of the script, for whom Setup starts odial: with the start switched off, odial runs again after an update if it ran before, and the start is still off. If it was stopped, it stays so |
| Dial of ASUS | Stand-in services with the same names, from a few lines of C# that Windows PowerShell can compile. Without being asked, with `/MERGETASKS=asusdial`, with `!asusdial`, after two updates, with `ASUSDialService` changed by somebody else, and with it removed. `AsusDialPadService` is never changed |
| Uninstalling | While odial runs: folder, shortcut, keys and notes are gone within ten seconds; the start types are back and the services run; the user's configuration is still there |

It cannot check the prompt for an administrator, the window with the offer, and the start as the ordinary user after it. Those are on the list for the laptop in docs/releasing.md, like everything that needs a touchpad.

### 9. Releasing

A job `windows-installer` in `ci.yml` (`windows-2025`, which has build 26100) runs the three scripts and uploads Setup and checksum as an artifact, for every push to `main` and every pull request. In `release.yml`, the job `github` downloads that artifact and adds both files to `gh release create`. So the file that was checked is published, and nothing is built twice. `github` and `opensuse` need `checks`, so a failure stops both.

For the laptop, the artifact of the branch is used. So it needs neither Inno Setup nor Python, and Windows treats the file as it will treat the real one.

## Risks / Trade-offs

- [Windows warns about a program that nobody has signed] → README: "More info", then "Run anyway", and how to compare the checksum with `Get-FileHash`.
- [Where Smart App Control is on, there is no such button, and odial cannot be installed] → README says it. Microsoft's own advice is to switch it off or to get a signed program. It is off on the laptop. A signature would be a change of its own.
- [A virus scanner distrusts odial] → README asks to report it. Nothing is hidden or packed.
- [Uninstalling from an account without administrator rights runs as the administrator, whom `odial --stop` does not see as the same user] → odial is then ended by force, and if the dial is on at that moment, its light can stay on. With the driver of ASUS, a swipe switches it off. The list for the laptop has this case.
- [An update by ASUS brings its services back] → odial waits and the settings window says why. The next Setup offers to switch them off again.
- [WMI is broken on a computer] → Setup says so and stops before it changes anything. Uninstalling goes on, see decision 5. Neither can be tried on GitHub.
- [The list for the laptop is not done before a release] → docs/releasing.md puts it before the tag.

## Migration Plan

On Windows nobody has odial yet. Whoever built it themselves stops it first; two would take each other's name, and the second one ends with a message. Going back is uninstalling. On Linux nothing changes.
