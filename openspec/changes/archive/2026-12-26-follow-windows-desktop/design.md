# Design

## Context

See proposal.md for the reasons and the specs for the behaviour. `prepare-for-windows` fixes the boundary: this change fills the parts `presence` and `desktop` of `odial::windows`, which are stand-ins until then. The names of their functions and types are those that `linux` has after that change.

Shared code that matters here: `daemon::operate` asks `Presence::check` before every effect and listens to `Presence::changed`. `main` gives it a channel with the active window (`config::Active`) and turns `Effect::HoldPointer` into the latest wish for the pointer.

### Seen on the PX13 as an ordinary user (2026-12-26)

Nothing was changed for this. The screen was locked by its owner.

| What | Result |
|---|---|
| `WTSQuerySessionInformationW` with `WTSSessionInfoEx` for the own session | Works although the service `TermService` is stopped. `SessionFlags` is 1, which means unlocked. The first call took 1.4 ms |
| `OpenInputDesktop` without a lock | Works, and the desktop is named `Default` |
| Both services of ASUS | May be opened with `SERVICE_QUERY_STATUS` and asked, about 0.2 ms each. A missing one gives `ERROR_SERVICE_DOES_NOT_EXIST` |
| Programs of ASUS | `AsusDialAgent.exe` is started by `ASUSDialService`. `AsusDial.exe` is an app from the Store and does not belong to a service. `AsusDialPadService` comes with the filter driver, so an update of the driver can start it |
| Programs that run as administrator | An ordinary program can read their path and their integrity level |
| Settings, Xbox | The window is an `ApplicationFrameWindow` of `ApplicationFrameHost.exe`, and has the id of the app itself. The app's own window, `Windows.UI.Core.CoreWindow`, is not always inside it |
| Firefox, Steam | The window has an application id. Visual Studio Code has none |
| Start menu, search and the picture of the lock screen | Programs of their own, in `C:\Windows\SystemApps` |
| Locked, with the desktop still named `Default` | `SessionFlags` is 0, which means locked, and `OpenInputDesktop` works and says `Default`. The program of the lock screen's picture was the active window |
| All questions of `check` together | 0.4 to 1 ms, the first time and later |
| `CM_Get_Device_ID_ListW` for the service `AsusDialPadDrv` | Has the touchpad. The first call takes about 25 ms |
| Processor time of `windows_desktop watch`, locked | 16 ms in a minute, after 60 ms for the start |
| `explorer.exe` | Has the desktop (`Progman`), the taskbars (`Shell_TrayWnd`, `Shell_SecondaryTrayWnd`) and the windows of the File Explorer (`CabinetWClass`) |

### Answers, and what is still open

"Open" is in docs/windows-trials.md, apart from the two about taps.

| Question | What it decides | Answer |
|---|---|---|
| Does a mouse hook stop movement, taps and presses of the touchpad? | Decision 1 | Yes for movements and presses. Taps were hidden by the driver of ASUS |
| Do touches and the hook work while a program of the administrator is active? | Whether the end of a touch can get lost, see decision 2 | No, neither. So the end can get lost |
| Does `AsusDial.exe` still react to touches when both services are stopped? | Whether that program counts as the ASUS dial too, decision 6 | Nothing was seen. Open: a look on purpose |
| Do mouse events from the touchpad carry the flag for injected events? | How the hook recognises clicks of odial, decision 1 | No, neither movements nor presses |
| How long after the finger has left does the click of a tap come? | `TAP_TIME`, decision 1 | Not measured, and not needed here: while the driver of ASUS switches the dial, it hides taps itself |
| How far does the pointer move before the hook is there? | Whether the hook is set for each touch or while the dial is on, decision 1 | Not measured. Here the driver hides movements on the dial, too |
| When does `SessionFlags` change: with the picture of the lock screen, or only with the password field? | Whether decision 5 is enough | It said locked while the picture was the active window and the desktop was not covered, so it does not need the password field. Open: the moment itself |
| Does a pause end by itself? | Decisions 5 and 6 | Yes. In the owner's use, Windows once covered the desktop for two seconds. The dial went off, and was on again right after, as the driver's |
| Does odial agree with the driver after each swipe? | Decision 6 | Yes, in the owner's use on 26 December. Open: after a restart and a long sleep |

Whoever has the driver of Windows on such a touchpad can measure taps with `examples/windows_touchpad.rs taps`.

## Goals / Non-Goals

**Goals:** no administrator rights; nothing stays held or changed, however odial ends; everything that decides is a pure function with tests that run on GitHub.

**Non-Goals:** telling the touchpad from other mice. Reaching programs of the administrator. Showing the reason for a pause in the settings window (`open-settings-on-windows`). Switching the ASUS dial off (`install-on-windows`).

## Decisions

### 1. The pointer: a low-level mouse hook for each touch

`SetWindowsHookExW(WH_MOUSE_LL)` on a thread of its own, set when a dial touch starts and removed after it. So nothing delays the mouse at other times, and a hook that Windows removed because it was too slow is replaced with the next touch, also if the last one is still there. Windows does not tell when it removes one.

What to let through is decided by a pure `Gate`, which gets the kind of event, whether it was injected, and the time:

| Event | While held | Up to `TAP_TIME` after release | Later |
|---|---|---|---|
| Movement | swallowed | passes | passes |
| Button pressed | swallowed | swallowed | passes |
| Button released | passes, unless its press was swallowed | the same | the same for three seconds after the touch, so the hook stays until then |
| Wheel | passes | passes | passes |
| Anything that a program injected | passes | passes | passes |

- **After the release**, because Windows makes the click of a tap only when the finger has left. By then odial has already let the pointer go. A real click in that short time is lost, which is the price. `TAP_TIME` is 300 ms, which is not measured. While the driver of ASUS switches the dial it is 0, because that driver hides taps, so no click is lost there. So on the PX13 the 300 ms never count.
- **Releases pass** unless their press was swallowed. The press may have been before the hook, and a button must not stay down.
- **What was swallowed is forgotten** when the next touch begins and three seconds after a touch (`MEMORY`). The hook does not see everything: Windows can drop it, and does not call it for a prompt or a program of the administrator. If the release came there, a later one belongs to another press, and swallowing it would leave that button down. The other mistake, a release without a press, does no harm.
- **The wheel passes**: one finger on the touchpad does not scroll, and scrolling is a function of the dial.
- **Injected events** (`LLMHF_INJECTED`) pass, because a function can send `BTN_LEFT` and others. The events of the touchpad do not carry the flag. Events with `output::MARK` pass too, so this change does not depend on how `read-windows-touchpad` sends them.

The thread is a `MessageThread`, and Windows calls the hook while it waits for messages. `main` has a `watch::Sender<bool>` for the wish, as on Linux. A task in the runtime (`pointer::follow`) passes the latest value on with `MessageThread::post`, and tries again if the queue is full. `PostThreadMessageW` would not reach the thread's function. With the wish to let go comes the `TAP_TIME` that counts at that moment. A timer (`SetTimer`) looks every 100 ms whether the `Gate` still needs the hook, and removes it if not. The state is in a thread-local `Cell`, because a hook gets no context. The hook does nothing but ask the `Gate`, with `pointer::passes`: no log, no lock, no allocation. For what passes it returns `CallNextHookEx`.

- **A tap that is over at once.** Both ends of a fast tap can arrive before `follow` runs, and the channel only keeps the last wish. It still tells that there was a new one. So another wish to let go, while nothing is held, means a whole touch, and gets its hook and its `TAP_TIME`. The channel stays the same on both systems. A touch that began during a pause is treated like that too, which only costs a click in the 300 ms after it.
- **odial hangs.** The hook is on a thread of its own, which would go on and keep every mouse still. So a wish does not hold for ever: while it lasts, `follow` renews it every 500 ms (`RENEWAL`), and without that the `Gate` opens after two seconds (`HOLD_LIMIT`). `follow` runs on the thread that handles the touches, so it stops together with them. If odial goes on and the finger is still there, the next renewal holds the pointer again, with a new hook.
- **A resting palm or thumb** on the dial holds the pointer as long as it rests, also that of another mouse. There is no limit for that. A finger that rests while the user reads the menu looks the same, and letting go then would move the pointer, or click, with the next small movement. Unlike with a hanging odial, the user can end it by lifting the hand. The touchpad's own mark for touches that are not meant cannot help, because the PX13 also gives it to touches on the corner icon. Whether it disturbs is still to be tried. If so, the rule belongs into `Dial`, which sees the movements.

`pointer::start` gets the function that sets the hook. So the tests can watch when there would be one and what it would stop, without setting a real one.

Windows removes the hook with the process, so there is no marker file and no recovery. `Desktop::close` ends the thread, which removes the hook.

Alternatives: `ClipCursor` lets clicks through. `BlockInput` and switching the device off need an administrator. Switching the touchpad off by its mode report would also stop the reports that odial reads, and would be a setting to give back. Keeping the hook while the dial is on is the way out if the pointer visibly moves at the start of a touch.

### 2. Programs of the administrator

Windows refuses keys from an ordinary program there, which is documented for `SendInput`. Its hook is not called there either, and no reports of the touchpad arrive, as `prepare-for-windows` has shown. This is not worked around: no `uiAccess`, no elevated helper.

So the end of a touch can get lost, and the pointer would stay held until the next touch. The remedy belongs to the touches, because only they see that the reports stop. A touchpad sends reports all the time while a finger rests. `read-windows-touchpad` owns that reader, and cancels a touch after 250 ms without a report. The case itself is still to be tried.

### 3. One helper for threads with messages

The pointer, the active window and the session each need a thread with a message loop. `prepare-for-windows` has the helper, `windows::messages::MessageThread`.

News of Windows about windows and desktops (`SetWinEventHook`) come to a function without context, too. `windows::events` has it once: it posts `NEWS` to the window of the thread, and nothing more until the thread has looked. So a program that changes its title all the time cannot fill the queue.

The pointer has its thread for itself. The others share nothing with it, so a slow answer there cannot delay the mouse.

### 4. The active window

`SetWinEventHook` with `WINEVENT_OUTOFCONTEXT` for `EVENT_SYSTEM_FOREGROUND`, for all programs, and for `EVENT_OBJECT_NAMECHANGE`, only for the process and thread of the active window. For all programs, that second event would wake odial for every changed name anywhere on the screen. It is set again for each new window, and only counts for the window itself (`OBJID_WINDOW`, `CHILDID_SELF`).

The callback only posts "look again" to its own thread. Reading a window can run other messages, so doing it in the callback could enter it twice. Looking means `GetForegroundWindow`. If that is null, which happens for a moment while the user changes windows, nothing is reported. Normally another event follows; to be sure, it looks again every 100 ms for up to two seconds. The first look is at the start.

A pure `describe` makes a `Window` from what was read:

- **Title:** `GetWindowTextW`, which does not wait for a hanging program.
- **Executable:** `QueryFullProcessImageNameW` with `PROCESS_QUERY_LIMITED_INFORMATION`.
- **Application id:** the property `System.AppUserModel.ID` of the window (`SHGetPropertyStoreForWindow`, so the thread needs COM), or else `GetApplicationUserModelId` of the process, which only apps in a package have. The first is also there for windows of Chrome that are an app of their own. An id that a program sets only for its process cannot be read.
- **Class:** `firefox 308046B0AF4A39CB`: file name without `.exe`, a space, the id; or one of them alone. `open-settings-on-windows` builds its `match` entries on this form. The real window classes, such as `MozillaWindowClass`, would match nothing in existing configurations.
- **Frames:** for the class `ApplicationFrameWindow`, title and id come from the frame, and the executable from the process of the `Windows.UI.Core.CoreWindow` inside it. If that is not there yet, the window is reported without an executable, and read again every 100 ms for up to two seconds.
- **Windows itself:** a window of `explorer.exe` that is not a `CabinetWClass` counts as no window: an empty `Window`, which gives the menu for all other apps. The same is true for programs in `\Windows\SystemApps\`, such as the start menu and the search.

The settings window is the program `odial-settings.exe` beside `odial.exe`. Both paths come from `QueryFullProcessImageNameW` and are compared without case. That it keeps the window before is a rule for both systems, so it moves from `ActiveWindow::update` in `kde` to `config::Active`:

```rust
impl Active {
    /// How it is when this window becomes active, or the settings window if there is none.
    pub fn after(&self, window: Option<Window>) -> Self;
}
```

Titles and programs do not get into the log.

### 5. Who is at the screen

A `Station` reads four facts, and a pure function decides. Tests use a simulated one.

| Fact | From | Must be |
|---|---|---|
| Own session, session at the computer's screen | `ProcessIdToSessionId`, `WTSGetActiveConsoleSessionId` | The same. `0xFFFFFFFF` means that Windows is just changing it, so nobody |
| Lock | `WTSSessionInfoEx`, `SessionFlags` | `WTS_SESSIONSTATE_UNLOCK`. "Unknown" counts as locked |
| Desktop that gets the input | `OpenInputDesktop`, and `GetUserObjectInformationW` for its name | Named like the desktop of odial's thread. Refused, or `Winlogon` or a screen saver, counts as covered |

The desktop alone is not enough for the lock: there are reports that it stays the user's own while only the picture of the lock screen is shown. It is still needed for the prompt for an administrator, which has a desktop of its own.

If the session cannot be read, that counts as away, with the error as the reason. So odial waits and asks again, instead of ending because Windows did not answer once.

The pure function is `presence::why_away`. The lock is looked at before the desktop, because it says more. `presence::Watcher` asks a `Station`, which is `session::Computer` outside of tests.

`changed` returns when there is news or every two seconds. The news are `WM_WTSSESSION_CHANGE` (`WTSRegisterSessionNotification`, a window with the parent `HWND_MESSAGE`) and `EVENT_SYSTEM_DESKTOPSWITCH`. The two seconds are for the services of ASUS, for news that come before the flag has changed, and for a registration that failed; that is logged and not an error. The `tokio::time::Interval` for it is a field: `operate` drops the future of `changed` with every touch, and a new `sleep` would never end while the touchpad is used.

After a pause the dial is off, as on Linux when another user was there. With the driver of ASUS, decision 6 then switches it on again if that one is still on.

### 6. The dial of ASUS

`prepare-for-windows` found two parts, and they need different answers:

| Part | What it does | odial |
|---|---|---|
| The driver `AsusDialPadDrv`, with `AsusDialPadService` | Switches its dial and the light with a swipe. While that is on, it hides movements and taps on the dial from the pointer, but not presses | goes along with it |
| `ASUSDialService`, with the apps that it starts | Shows the dial of ASUS and carries out its functions | pauses while it runs |

#### Going along with the driver

`windows::asus` has `switch() -> watch::Receiver<Option<bool>>`. `main` gets it as `Desktop::switch`, which is always `None` on Linux, and passes it to `operate`. That would have too many arguments, so everything that it follows is in one, `daemon::Inputs`.

- `Some(on)`: the driver decides. That is so if a present device has the driver `AsusDialPadDrv`, `MainParameters\DIAL` exists and is not 0, and `AlgoParameters\DIAL_PARAM_07` exists.
- `None`: odial decides by its own gestures, as on Linux.

Which driver a device has is asked with `CM_Get_Device_ID_ListW` and the name of the driver. It is not compared with the touchpad that odial has opened: that driver is only for this touchpad, and there is one.

A thread waits with `RegNotifyChangeKeyValue` for the key `Parameters` with all that is in it, which ordinary users may read, and reads the values again after each change. An update of the driver can remove the key and add it again. So if the key is gone, the thread looks for a new one at once. As long as the driver has no dial, it looks every five seconds: nobody tells about a new key, or that the touchpad has got the driver. The thread ends when all receivers are gone.

`Dial::follow(Option<bool>)` is new and pure. With `Some`, it switches the dial to that state, a touch that starts on the icon does nothing, and there is no idle time. An unused dial still leaves the screen. With `None`, the dial stays as it is. `operate` calls it after `arrive`, which is also the start, and after each change. Changes during a pause wait for its end: `shut_down` has switched the dial off for the pause.

With `Some`, the light is left alone: in `arrive`, for `Effect::Switch` and at the end. That is a rule of its own, `light::Lamp`, so that it can be tested without `main`.

So `activation_time`, `swipe` and `idle_timeout` have no effect there. The README says so. (`switch-by-swipe` has removed the first two since then, on both systems.)

#### Pausing for the service

It uses the same way as "someone else is at the screen": `operate` already switches the dial off, releases the pointer, reads touches without using them, and asks before every effect. So the answer gets a reason:

```rust
/// Whether odial may act now.
pub enum Standing {
    Here,
    /// Not now, and why, for the log.
    Away(String),
}
// Presence
fn check(&mut self) -> impl Future<Output = io::Result<Standing>>;
```

`operate` logs "{reason}, so the dial pauses" whenever the reason is new, now also at the start. "Runs" covers starting and stopping too, so that this is only one line. On Linux the reason is always "someone else is at the screen". This changes `session`, the stand-in, `tests/daemon.rs`, `tests/log.rs` and `tests/session.rs`, and nothing that the other stages own. The alternative, a second trait or channel for ASUS, would double the checks in `operate`.

`windows::asus` asks the service manager for `ASUSDialService`: `OpenSCManagerW` with `SC_MANAGER_CONNECT`, `OpenServiceW` with `SERVICE_QUERY_STATUS`, `QueryServiceStatusEx`.

- **Any state but `SERVICE_STOPPED` is in the way**, also while it starts or stops. A missing service is not. If Windows refuses the answer, the service counts as in the way, with that as the reason.
- **ASUS is asked before the session**, so that locking the screen does not add lines to the log while the ASUS dial runs.
- **Handles are closed at once.** A service that is deleted while someone has a handle only disappears when that is closed. An update by ASUS that deletes and creates its service would then fail because of odial. `NotifyServiceStatusChange` needs such a handle, and that is why odial asks every two seconds instead.

`asus::in_the_way()` gives the reason, if there is one. It is public in the library, because the settings window needs the same answer later.

`AsusDialAgent.exe` ends with the service. `AsusDial.exe` can go on alone; nothing was seen to react then.

### 7. The light during a pause

With the driver of ASUS, odial never touches the light. Otherwise:

| When | Light |
|---|---|
| odial starts while the ASUS dial runs, or in a remote session | Not touched, because `arrive` is only called for `Here` |
| A pause begins while odial's dial is on | Switched off once. That is an effect that gives something back, so `operate` carries it out although odial is already away. Otherwise a light would stay on that nobody owns |
| A pause begins while odial's dial is off | Not touched |
| odial goes on | Switched off in `arrive`, as after a crash, because ASUS may have left it on |

In the second case ASUS can be up to two seconds ahead. If the user switches its dial on in that time, the light can go off although the ASUS dial is on. That only affects the light, and only once.

## Risks / Trade-offs

- [The state of the driver is not documented by ASUS, so an update can move it] → odial then uses its own gestures, and the log says at the start who switches the dial.
- [`AsusDialPadService` is stopped, and the driver no longer switches by itself] → Not known. The README says to leave that service on, and the installer does not touch it.
- [Another program with a mouse hook, or a very busy computer, makes Windows drop the hook] → The pointer moves for the rest of that touch. The next one has a new hook.
- [odial hangs while the pointer is held] → The pointer is free again after two seconds, see decision 1. On Linux it is not, but there only the touchpad stands still, and other mice go on.
- [A palm rests on the dial while another mouse is used] → That mouse stands still until the hand is lifted, see decision 1.
- [A menu closes for a moment while Alt + Tab is shown, because that belongs to `explorer.exe`] → Accepted: the next window would change the menu anyway.
- [Asking every two seconds costs power] → A few short calls, below a millisecond together. An idle example took 16 ms of processor time in a minute.
- [Any program of the user can post the wish to hold the pointer to odial's window] → It could just as well set such a hook itself.
- [The laptop has the Home edition, which cannot be reached by remote desktop] → That scenario is only tested with the simulated station.
- [This change and the others add features of the crate `windows` in the same lines of `Cargo.toml`] → One feature per line, so that conflicts are easy to solve.
