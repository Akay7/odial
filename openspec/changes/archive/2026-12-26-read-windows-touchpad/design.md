# Design

## Context

See proposal.md for the reasons and the specs for the behaviour. This stage fills the Windows parts `devices` and `output` of the boundary in `prepare-for-windows` (its design, decision 2). It can be made at the same time as `follow-windows-desktop` and `connect-windows-programs`.

`operate` ignores touches while its `Presence` says that nobody is at the screen. The stand-in on Windows always says that, until `follow-windows-desktop` replaces it. So `odial` itself still does nothing after this stage, and what needs the laptop is tried with an example. It is `examples/windows_dial.rs`; `windows_touchpad.rs` from stage 1 stays as it is, because `follow-windows-desktop` still uses it.

### Seen on the PX13 (Windows 11, ordinary user, 2026-12-26)

This adds to the table in `prepare-for-windows`. Only reading was tried.

| What | Result |
|---|---|
| Path of the touchpad for Raw Input | `\\?\HID#ASCF1A03&Col02#…`, vendor and product `2808:0357`, page 0x0D, usage 0x05 |
| Its name as a HID device | "HIDI2C Device" by "Microsoft", so of no use for finding it |
| Input report | Number 4, 48 bytes. Contact count and scan time, five contacts with tip, confidence, id 0 to 5, X and Y, and some fields of the maker on page 0xFF01 |
| Longest feature report | 257 bytes. Report 0x0D has four bytes after its number |
| Brightness by WMI | 101 levels. The first question takes about 80 ms, later ones 4 ms |
| Starting `cmd` | About 35 ms. With `output::read`, `echo 1` takes 75 to 100 ms, most of it for finding the thread, see decision 6 |
| `odial --value`, both names | 45 to 65 ms. The numbers were those of Windows |
| Fields of the maker in a report | Eight numbers at its end, bytes 29 to 47 |

`tests/dial.rs` has the same far corner, 4010 and 2443, from the touchpad on Linux.

### Answers of stage 1 that decide something here

They are in the table "Tried on the PX13" of `prepare-for-windows`.

| Question | Answer |
|---|---|
| Positions compared with the layout | The same. Nothing to convert |
| Length of the light report | 5 and 257 both work; 257 is used, see decision 4 |
| The driver of ASUS without the services | It passes on all reports, also while its own dial is on. It can hide touches from the pointer, which concerns stage 3 |
| Touches while a program of the administrator is active | None, not even the lift. Decision 3 ends the touch |

### Seen in the owner's use (2026-12-26)

With the finished programs, not with the example.

| Question | Answer |
|---|---|
| Does Windows remove the touchpad during sleep? | No, not in "Modern Standby", which this laptop has. It slept four times while odial ran, for up to four minutes, and touches came again each time without a new start of odial. Hours were not tried |
| Are real reports read right? | Swipes, turns, taps and a finger that rests for two seconds were each one touch, with the right function on the dial |
| Does changing the brightness work with the rights of the user? | Yes, about 290 steps, from 0 to 100 |
| Does the touchpad send anything while it is switched off in Windows? | Not tried, see docs/windows-trials.md |

## Goals / Non-Goals

**Goals:**

- Decisions are pure functions: choosing the touchpad, contacts to touches, keys to events, steps of the brightness.
- `cargo test` never presses a key, changes the brightness or needs a touchpad.

**Non-Goals:**

- The mouse hook, the active window, presence and the services of ASUS (stage 3). Pipes, restarting, log files and programs without a console (stage 4). Icons and the style `windows` (stage 5).
- Touchpads that are no precision touchpads.

## Decisions

### 1. Finding the touchpad

`GetRawInputDeviceList` lists the devices, and `GetRawInputDeviceInfoW` gives path, vendor, product, page and usage (`RIDI_DEVICENAME`, `RIDI_DEVICEINFO`). A pure function, `touchpad::choose`, chooses the first one with page 0x0D and usage 0x05 whose path names one of the makers, without regard to case. On Linux that is the start of the device name; on Windows the same id stands after `HID#`. The list of makers and the exceptions in `TOUCHSCREENS` are shared: `touch::is_from_asus`. The usage already leaves out touchscreens, which have 0x04.

As on Linux, an ASUS touchpad that odial does not know is found too, and then needs a `[layout]`.

### 2. Reading with Raw Input

`TouchReader` on Windows owns a thread with a message-only window. The thread registers for page 0x0D, usage 0x05 with `RIDEV_INPUTSINK | RIDEV_DEVNOTIFY`. That gives a copy of all reports, whichever program is active, and takes nothing from Windows. `Touches::next` receives from a channel, which is safe to cancel. Dropping the reader closes the window and waits for the thread.

- One `WM_INPUT` can hold several reports: `RAWHID` has `dwCount` of them, each `dwSizeHid` bytes long. Reports of other devices are ignored by `hDevice`.
- Windows sends the reports for one usage to only one window of a program. So there is one `TouchReader` in a program at a time.
- The tests give the reader another source of reports with `with_source`, because a `WM_INPUT` that they post has no data.
- `HidP_*` reads a report with the description from `RIDI_PREPARSEDDATA`: `HidP_GetUsages` for tip (0x42), and `HidP_GetUsageValue` for id (0x51), X, Y, contact count (0x54) and scan time (0x56). The contacts are the link collections that have X. The far corner is `LogicalMax` of X and Y. Only the first contacts, as many as the count says, are valid; the rest is zero.
- A message is outdated if it is more than a second older than now, as `MAX_AGE` on Linux. `GetMessageTime` and `GetTickCount` start again at zero after 49.7 days, so the difference is taken with `wrapping_sub`.
- The age is asked twice. The thread asks when it reads a message, because reports may be missing if it did not run. `next` asks when the dial takes the touches, because the dial has a thread of its own that can be busy: `Backlog` then ends the touch and leaves out the rest until the next one starts, as on Linux.
- After registering, the reader looks whether the touchpad is still there. Windows does not tell of a removal before that.
- If Windows reports the removal of the touchpad (`WM_INPUT_DEVICE_CHANGE`), `next` returns an error, and odial ends as on Linux. In `connect-windows-programs`, `odial --session` then starts it again. During sleep the touchpad stays registered, so reading just goes on.

Alternatives: Windows refuses to open the collection for reading. Pointer messages (`WM_POINTER`) only go to the active window. A driver would need a signature.

### 3. From contacts to touches

The new module `contacts` is shared, although only Windows uses it, so its tests also run on Linux. It has two parts, and `Fingers` joins them:

- `Frames` puts reports together. Some touchpads send the contacts of one frame in several reports: the first has the count, the others have 0 and the same scan time. The PX13 always sends one report. A count of 0 when nothing is expected is a frame without fingers. A frame that stays incomplete counts as lost.
- `ContactTracker` turns frames into the same `Touch` values as `TouchTracker`. The cases of `tests/touch.rs` that are about fingers run through both.

A finger is a contact with tip. Its confidence is ignored, as on Linux: the PX13 marks touches that begin at the corner icon as not meant from start to end, so leaving them out would block the swipe and holding the icon. The mark is dropped where a report is read, so `Contact` does not have it. A contact that is missing in a complete frame has lifted.

Windows cannot be asked whether a finger is down now, as `read_state` does on Linux. Instead:

| Event | Effect |
|---|---|
| Start, an outdated message, an incomplete frame, a report that cannot be read | The touch is cancelled. All fingers are ignored until none is down, or until the touchpad is silent |
| Silence: no report for 250 ms. A message without any report does not count as one | The touch is cancelled, and the next finger is a new one |

The silence is important: without it, a lift that odial does not get would leave the pointer held. That can happen when a program of the administrator or a prompt comes up. The kernel of Linux does the same for these touchpads after 100 ms, because they must keep sending while a finger rests. The PX13 sends about every 4 ms while a finger rests, which was tried. A `SetTimer` of the reader's window measures the time. `WM_TIMER` comes only when no other message waits, so a busy computer does not end a touch.

### 4. The light

`light::reports` stays shared. On Windows, `Light` opens the path of the touchpad for writing only and sends both reports with `HidD_SetFeature`. According to its documentation, the length must be `FeatureReportByteLength` of the collection, so the five bytes are filled up with zeros to 257. `Devices::check` opens the light, and not `open` as on Linux, because no rights are lost in between. The log names an error, and odial goes on without a light.

### 5. Keys, mouse buttons and scrolling

A pure function turns `Action::Keys` into a list of events, and one other function sends it with a single `SendInput`, so that nothing comes between. `config` also allows `BTN_LEFT` to `BTN_TASK`, so mouse buttons need a match too:

| Keys | Sent as |
|---|---|
| Letters, digits, F1 to F24, modifiers, arrows, number pad, most keys of other countries | Scan code with `KEYEVENTF_SCANCODE`. The codes 1 to 83 are the numbers that Linux uses too. The arrows and others get `KEYEVENTF_EXTENDEDKEY`; without it they are digits of the number pad |
| Pause, volume, media, browser and program keys, Help, Sleep, and Hangul and Hanja | Virtual key, because they mean a function and not a place |
| `BTN_LEFT`, `BTN_RIGHT`, `BTN_MIDDLE` | Mouse button |
| `BTN_SIDE` and `BTN_BACK`, `BTN_EXTRA` and `BTN_FORWARD` | `XBUTTON1` and `XBUTTON2` |
| `KEY_BRIGHTNESSUP`, `KEY_BRIGHTNESSDOWN` | A step of decision 7. The other keys of the shortcut are not pressed: Win or Alt without another key would open a menu |
| All others, such as `BTN_TASK`, `KEY_FN` or `KEY_POWER` | No match: nothing of that shortcut is sent |

`KEY_KATAKANA`, `KEY_HIRAGANA`, `KEY_KPEQUAL` and `KEY_KPJPCOMMA` have scan codes, but no layout of Windows gives them the right meaning. So they have no match either.

The tests compare the table with the layouts of Windows for the USA, Germany, Japan and Brazil. They read the tables in the files of the layouts (`kbdus.dll` and others). `MapVirtualKeyExW` would need `LoadKeyboardLayoutW`, which can add a layout to those of the user.

The table can also be read from code to `Key`, which `open-settings-on-windows` needs for keys that its window cannot name (`keys::code`, `keys::from_code`).

`Output::offer` names each key without a match once in the log. It needs no device, so nothing else happens there.

Scrolling is one `MOUSEEVENTF_WHEEL` with 120 for each step, which is also the fine value that `actions` asks for.

Every event has `output::MARK`, `0x6f64_6961`, in `dwExtraInfo`. The mouse hook of `follow-windows-desktop` lets events with it through. This change adds the constant.

`perform` does not return an error if `SendInput` fails, unlike on Linux, where that means a broken device. Here it means that a prompt of Windows is in front just now. It is logged, and the keys are released once more in case some were pressed. If a program of the administrator is in front, Windows drops the events without telling.

### 6. Commands

`output::shell` builds `cmd /D /S /C "<command>"` with the full path of `cmd.exe` in the system folder. The command is added with `raw_arg`: the usual quoting of Rust is not understood by `cmd`. `/S` removes only the outer quotes, and `/D` keeps `AutoRun` entries of the registry out. The process gets `CREATE_NO_WINDOW`, no input, and the folder of odial in front of `PATH`. It starts in the user's folder. `cmd` would look for programs there first, so a file `odial.cmd` in it would win over odial, which was tried. The variable `NoDefaultCurrentDirectoryInExePath` prevents that. `cmd` only reads the first line of a command, which the default configuration says.

`run_command` stays shared: it starts, does not wait, and logs a failure. These commands go on when odial ends.

Value commands must be stopped with everything they started. `read_value` in `display` does that with a process group. So starting and stopping them is in the part `output`, as `output::read(command, limit)`, which `prepare-for-windows` has already moved there for Linux; what the text means stays in `display`. Its tests are in `tests/commands.rs` and run on both systems. On Windows it uses a job object: `cmd` starts with `CREATE_SUSPENDED`, is assigned to the job and then resumed, so that no child can escape. The standard library does not give the thread, so it is found with `CreateToolhelp32Snapshot`. That goes through all threads of the computer, which takes about 60 ms with 6,300 of them. The dial has only one thread, so `spawn_blocking` does it on another one. After the limit, `TerminateJobObject` ends all of them. What a command has started in the background goes on if the command itself ends in time, as on Linux. A program that keeps the output open counts as the command, and what `start /b` starts always does, even with `>nul`.

Creating the process directly in the job (`PROC_THREAD_ATTRIBUTE_JOB_LIST`) would need no search, but then odial would have to make the pipes and the command line itself.

`cmd` writes in the older code page of the terminal, and many programs in UTF-8. `output::text` takes what is no UTF-8 for the first, so that a value can be `20 °C`.

PowerShell was the alternative for all commands. It takes longer to start than a value may.

### 7. Brightness and `odial --value`

The brightness uses WMI (`root\WMI`): `WmiMonitorBrightness` for reading and `WmiSetBrightness` for changing. An ordinary user may read and change it. WMI wants to act with the rights of the user (`CoSetProxyBlanket` with `RPC_C_IMP_LEVEL_IMPERSONATE`) for each of its objects, or says that access is denied. If several screens are built in, the first one that is on counts. The change has no `Timeout`, because the next step may already wait. A thread that starts with the first step keeps the connection. It takes all steps that wait, applies them one after another within 0 to 100, and sets only the result. During a rotation it goes on from its own value, because the screen can lag behind. After a second without steps it asks for the real one again. Without a built-in screen, WMI has no active instance, or says that it does not support this; that is logged. An answer that takes too long is no error for WMI, so odial makes one of it. Windows has no texts for the errors of WMI, so odial has its own for the likely ones.

`odial --value volume|brightness` exists only on Windows, and not together with other options. It prints a whole number and ends with status 0, or explains on the error output and ends with status 1. It runs before any device or configuration is opened. The volume comes from Core Audio: `GetDefaultAudioEndpoint` and `GetMasterVolumeLevelScalar`. As on Linux, it does not say whether the sound is muted.

A step is 2 percentage points, as Windows has it for the volume. The first trial had 5, which jumped.

By the times in the table, a value takes about 150 ms, of 500 that are allowed. That was too slow in the first trial: the number was 0.3 seconds behind the finger. So odial answers these two commands itself; see `show-values-at-once`.

Alternative for the brightness: the device `\\.\LCD`. It is simpler, but was not tried and is older than what Windows itself uses.

### 8. Default configuration

`config::DEFAULT_CONFIG` is `config/default-windows.toml` on Windows, so the settings window uses it too. It differs from `default.toml` only in the value commands, the examples, the comments, and the thresholds of Volume and Brightness: 10 degrees, because a step is so small. One turn is 72 %. It has no `icon` yet and keeps `style = "classic"`; `show-dial-on-windows` changes both. A test on both systems compares titles, order, actions, units, settings, and the thresholds of functions without a value. Existing files from Linux work: their value commands just give no value.

### 9. Rights

Every program of a user can use Raw Input, so odial cannot keep the touchpad to itself as on Linux. There is nothing to grant or give up. `known_first` is false on Windows, so a configured `[layout]` comes first, as in a build from the source folder on Linux. Touches reach the log only at the level `trace`.

## Risks / Trade-offs

- [Another touchpad sends nothing while a finger rests, so holding the icon fails] → The PX13 does send. For another one, the time would have to be longer.
- [A palm on the dial counts as a finger] → The same as on Linux. The dial has to be on for it to do anything.
- [A finger comes from the window of an administrator to the dial without lifting, and is taken for a new touch] → Accepted. It needs the dial to be on and the finger to be there at that moment.
- [The user holds Ctrl, and a function of the dial also presses and releases it] → Not tried. Windows has one state for all keyboards, so Ctrl should then be up for programs until the keyboard repeats it or the user presses it again. On Linux the virtual device has a state of its own. `add-modifier-keys` leaves out the keys that are held, and has the trial.
- [Programs that a command starts inherit `NoDefaultCurrentDirectoryInExePath`, so a script of the user no longer finds programs in its own folder without `.\`] → Accepted. Only what the dial starts has it, and the default configuration says it.
- [Windows opens a program that the dial starts behind the others, because odial is not the active program] → Not tried, see docs/windows-trials.md. An empty mouse event with `SendInput` before the start is the remedy. It works for the settings window, see `settings-by-holding-on-windows`.
- [The reports in the tests are made by hand from the real description, because nobody was there to touch the touchpad] → Their order, marks and times are those seen in stage 1. No real ones were recorded, but the finished odial has read them right, see "Seen in the owner's use".
- [The description of the reports in the tests is a format that Windows does not document] → It has been stable for many versions. If another version on GitHub refuses it, that test runs on the laptop only.
- [The touchpad is switched off in Windows, also automatically while a mouse is connected] → It should send nothing then, so the dial does not work. The README says so. Not tried, see docs/windows-trials.md.
