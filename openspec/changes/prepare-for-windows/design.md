# Design

## Context

See proposal.md for the reasons and the order of the seven changes.

The decisions are already pure: `config`, `dial`, `daemon::operate`, `setup`, and `picture`, `look`, `place` and `drag` in the display. `daemon` reaches the system through the traits `Touches`, `Presence` and `Machine`. Everything else is Linux: `evdev`, `uinput`, `hidraw`, D-Bus, KWin, logind, Unix sockets, signals, systemd, Wayland, fontconfig. `evdev::KeyCode` is also in `config` and in the settings window.

### Seen on the PX13 (HN7306EAC, Windows 11, ordinary user, 2026-12-26)

| What | Result |
|---|---|
| Touchpad collection `HID\ASCF1A03&COL02`, `2808:0357` | A precision touchpad (page 0x0D, usage 0x05), five contacts per report, report 4 |
| Range of X and Y | 0 to 4010 and 0 to 2443. The layout of `config` is in the units that the touchpad itself reports, so it should fit unchanged |
| Feature report 0x0D, four bytes after the id | Present in that collection (page 0xFF00). It is the one that switches the light on Linux. The longest feature report there has 257 bytes |
| Opening the collection | For reading: "sharing violation", because Windows has it. For writing alone: works without administrator rights |
| ASUS | The services `ASUSDialService` and `AsusDialPadService`, and the program `AsusDial.exe` |
| Driver of the touchpad collection | `AsusDialPadDrv` by ASUS. It stays when the services are stopped |

### Tried on the PX13 (2026-12-26)

With the first version of `examples/windows_touchpad.rs` and the owner's fingers. The services of ASUS were stopped for it and started again.

| Question | Answer |
|---|---|
| Positions compared with the layout | They fit. Swipes began between 3891,8 and 4010,57, circles went from 208 to 907 and from 162 to 927, and the centre was touched around 565,580 |
| Length of the buffer that switches the light | 5 and 257 bytes both work |
| Without the services, does the driver of ASUS still act? | **Yes: it goes on hiding the dial from Windows.** In the second test, movements and taps on the dial never reached the pointer, although nothing held them; touches beside the dial did. In the first test all movements came through. So the driver has its own dial that is on or off, see below. It stayed on when the services stopped |
| How does the dial of ASUS go on and off? | By the swipe from the corner icon, once per swipe, together with the light. Seen five times, also after the owner had ended `ASUSDialService` and the apps of ASUS, with only `AsusDialPadService` running. **Not tried with certainty** with both services stopped |
| Does a low-level mouse hook stop the touchpad? | Yes. All 869 movements of two circles were stopped, and the pointer stood still. The events are not marked as injected |
| When does a click come? | Pressing the touchpad down gives its click at once, and the hook stops both parts of it. **Still open** for a tap, because the driver of ASUS hid all taps. It does not matter while that driver switches the dial, see decision 1 of `follow-windows-desktop` |
| Without the services, does `AsusDial.exe` still run and react? | It keeps running. No reaction was seen |
| While a program of the administrator is active | No reports arrive, not even the end of a touch, and the hook sees nothing |
| Does a resting finger keep sending? | Yes, about every 4 ms, also at the same position |
| Confidence | **Touches that begin at the corner icon are marked as not meant from start to end**, those on the dial are not. So this mark must not decide about touches |

#### The dial in the driver of ASUS

`AsusDialPadDrv` is the driver of the touchpad's collection, not only a filter on top. Its setup file (`oem103.inf`) names its settings, which are below `HKLM\SYSTEM\CurrentControlSet\Services\AsusDialPadDrv\Parameters`. Ordinary users may read them, only administrators may change them:

| Setting | Meaning in the setup file | Here |
|---|---|---|
| `MainParameters\DIAL` | None given. 0 in a new installation | 1 |
| `AlgoParameters\DIAL_PARAM_02` | How the dial is switched: 1 by holding, 2 by swiping, 3 both | 2 |
| `AlgoParameters\DIAL_PARAM_07` | "store Dial enable status" | 1 while the dial of the driver is on, 0 while it is off. It changed with each swipe, at most a quarter of a second later |

**Decision:** odial goes along with this dial instead of fighting it. While that driver is in use, its state switches the dial of odial, and odial leaves the light alone. Then both can never disagree, and no setting of ASUS is changed. Only `ASUSDialService` must be off, because it is what reacts to the dial. `AsusDialPadService` stays. `follow-windows-desktop` builds this, in its decision 6.

The alternative was to set `DIAL` to 0 and let odial do everything. That needs an administrator, changes a setting that ASUS does not document, and an update could undo it.

## Goals / Non-Goals

**Goals:** one code base; the Linux programs behave as before; the boundary is so clear that changes 2, 3 and 4 can be made at the same time.

**Non-Goals:** anything a user could use on Windows. Windows 10 and ARM. Replacing the driver of ASUS.

## Decisions

### 1. Platform modules in the existing crates

Each crate gets a folder `linux` and a folder `windows`, chosen with `cfg(target_os)`. The present Linux modules move to `linux`, as unchanged as possible. What was mixed is split: a shared module has the rules, and `platform` has the part of the same name for the system. Dependencies go below `[target.'cfg(...)'.dependencies]`. For Windows that is the crate `windows` by Microsoft (MIT or Apache-2.0).

Separate crates per platform were the alternative. The parts are small and used in one place, and packaging and `notices.py` can stay as they are.

### 2. What a platform offers to the driver

`main` keeps what both systems share. The rest is behind functions and types with the same names in `odial::linux` and `odial::windows`, re-exported as `odial::platform`:

| Part | Offers | Windows: made by |
|---|---|---|
| `privilege` | `with_granted_group`. On Windows there is nothing to give up, so it is finished | here |
| `devices` | Opening the touchpad, its touches (`Touches`, far corner, vendor and product) and light, in three steps: `Devices::open`, `check` once the configuration is known, `start` once odial may run | 2 |
| `output` | `Output` with `offer` and `perform`; `shell`, which builds a command for the system's shell; `read`, which runs a value command with a time limit and ends it with its children | 2 |
| `presence` | `connect`, which gives a `Presence` | 3 |
| `desktop` | `Desktop::connect` and `close`, with `windows`, the active window, and `pointer`, the wish to hold the pointer | 3 |
| `link` | `Link`: previews from the settings window, one instance, and reload and stop as one stream of `Control`. `ToDisplay`, the way to the display, with `reach` and `send` | 4 |
| `files` | Folders for configuration, state and what lives as long as the session | 4 |
| `log` | `start`, which decides where the log goes. On Windows the error output until 4 | 4 |
| `scheme` | `chosen`, the colours of the desktop, for the two programs that draw | 5 |

On Linux, `desktop` and `link` share one connection to D-Bus. So there `Desktop::connect` finds out that odial already runs, and `Link::previews` gets the previews from `Desktop`. On Windows, `Link::open` is the place for the first and `previews` for the second. The errors that only the user can fix, `daemon::UserError`, are shared.

In the log on Linux, messages that moved have another module in front, such as `odial::linux::desktop`. `ODIAL_LOG=odial=debug` works as before.

`light::reports`, `Touch` and `Point` stay shared. The mark of odial's own events, `output::MARK` (`0x6f64_6961`), is there from the start, because 2 sends it and 3 looks for it.

On Windows every part starts as a stand-in that is missing: no touchpad, no light, no window, nobody at the screen. The daemon can already live without most of them. So 2 to 5 each replace their own files, and do not touch those of the others. Every stand-in has the comment `STAND-IN`, so that `install-on-windows` can look for it. `files` gets its final folders here already, because `--check` needs them: `%APPDATA%\odial` for the configuration, `%LOCALAPPDATA%\odial` for the rest. Both come from the environment variables, so that tests can use other folders. Without a complete path in them, `configuration` and `state` are errors and guess nothing. `files::session` is also below `%LOCALAPPDATA%\odial`, and makes that folder, because Windows has none that is emptied when the session ends. It cannot fail, so without that path it takes `odial` in the folder for temporary files.

Touches, windows, the end of the session and the mouse hook all arrive through the message loop of a window. So `windows::messages` has one helper for that: a thread with an invisible window, which hands messages to a function and ends cleanly. The window can be a top-level one, because Windows does not tell others about the end of the session. 2, 3 and 4 each start their own:

- `MessageThread::start(name, kind, setup, handle)` calls `setup` on the thread and reports its error. `handle` gets what `setup` has made with each message, and may answer it. Dropping the `MessageThread` drops that on the thread, while the window still exists, and waits for the end.
- `WM_CLOSE` from others does not end it, but `handle` sees it.
- If a message comes while `handle` is busy, an own one (from `WM_APP` on) waits for its turn, in order, and Windows answers all others.
- Nobody but its owner can end the thread. Messages have to be posted to its window: `PostThreadMessageW` does not reach `handle`.

The name `messages` is taken by this. 4 needs another one for what the programs send each other.

Three parts exist only on Windows and are not in the table: `messages` (here), `asus` (3), which says whether the dial of ASUS is in the way, and `settings` (6), which finds and raises the settings window.

The other two programs have parts of their own, in `display/src` and `settings/src`:

| Program | Part | Offers | Windows: made by |
|---|---|---|---|
| `odial-display` | `run`, `Requests`, `OwnArguments`, `is_for_the_user` | The dial on the screen, requests to read the configuration again, options that only one system has, and which errors only the user can fix | 5, and 4 for receiving |
| | `fonts` | `find`, the font for a letter. Without an answer, all fonts are read, which is slow | 5 |
| | `icons` | `open`, the content of an icon that the configuration names | 5 |
| `odial-settings` | `window_settings` | What is special about the window. It fails on Windows, so the window does not open | 6 |
| | `applications` | `installed`, the programs to choose from. Merging and recognising them is shared | 6 |
| | `link`, `service` | `connect`, `raise` and `apply` | 6 |

No trait for the whole platform: there is only ever one per build, and the compiler checks that both have what `main` uses.

### 3. An own type for keys

`config::Key` is the kernel's number with its name, such as `KEY_VOLUMEUP`, from a table that a test on Linux compares with `evdev`. So files keep their format, and each system accepts the files of the other. `linux::output` sends the number as it is, and numbers without a name are refused as before. The settings window uses the same table.

### 4. Rules of the preview without D-Bus

`preview` is split into its rules, which are the current menu, taking and replacing a preview, and its end with its window, and the connection. The rules stay in `preview` and are tested without a bus. The connection by D-Bus moves to `linux::link`. `preview::Desk` does not know how windows are told apart: on D-Bus by their names, on Windows by the number of a connection. `show` says whether the window is another one than before, and then the connection has to call `leave` when that one ends.

### 5. Line ends

Git on this laptop turns line ends into CRLF. That breaks the scripts, `default.toml` as text in the program, and the pictures that `display/tests/classic.rs` compares. `.gitattributes` keeps them at LF. In a working tree from before, `git ls-files --eol` still shows CRLF until the files are written again.

## Risks / Trade-offs

- [An update of the driver of ASUS no longer has that state, or in another place] → odial then switches its dial by its own gestures, as on Linux. If the driver goes on switching the light too, both have to be off at the start to agree. The list for the laptop before a release would show it.
- [Moving files breaks something on Linux] → A step without changes in behaviour, and `tests/vm/run.sh` passes on Linux before it is merged.
- [The stand-ins stay unnoticed] → `install-on-windows` has a task that none is left. Since then, `tests/stand_ins.rs` looks for them.
- [GitHub does not check the programs on Windows yet] → Its job is written, but needs a permission to push it. It belongs to task 5.1 of `install-on-windows` now. Until then, the checks run on the laptop.
