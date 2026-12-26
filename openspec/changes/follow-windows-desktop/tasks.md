# Tasks

"On the laptop" means the PX13 with Windows, "on Linux" a computer or GitHub with Linux. `prepare-for-windows` must be finished. Group 7 also needs `read-windows-touchpad`.

## 1. Measuring the hook

- [ ] 1.1 On the laptop: let `examples/windows_touchpad.rs` also print, for each mouse event in the hook, its kind, its flags and the time since the finger landed or left, and how far the pointer moved before a hook set at that moment took effect. (The mode `taps` is there, but was never run.) Try 20 taps, 20 presses and 20 circles, with the dial of the driver of ASUS switched off by a swipe, because it hides them otherwise. Fill the answers in "Not known yet" of design.md and choose `TAP_TIME`; every row for task 1.1 has an answer *(not tried; dropped: while the driver of ASUS switches the dial, it hides taps and movements itself, and `TAP_TIME` is 0. The 300 ms only count for another driver, which nobody has here. design.md says what is not measured)*
- [x] 1.2 Read the answers of `prepare-for-windows` again; decisions 1, 2 and 6 in design.md say what holds, and `openspec validate follow-windows-desktop --strict` passes

## 2. Shared rules

- [x] 2.1 Write failing tests in `tests/daemon.rs` for `Standing`: a pause begins and ends as before, a second reason during a pause carries nothing out, and stopping during a pause touches nothing. Extend the one test in `tests/log.rs`: each new reason is in the log once, also at the start. Then change `Presence::check`, `operate`, the Linux presence and the stand-in; `cargo test --workspace` passes on both systems
- [x] 2.2 Write failing tests for `Active::after`: another window, the settings window after Firefox, and the settings window first. Then add it and use it in `ActiveWindow::update`; `tests/kde.rs` passes unchanged on Linux

## 3. Pointer

- [x] 3.1 Write failing tests for `Gate` with every row of the table in design.md, a press before the touch with its release during it, a press during the touch with its release after it, and a second touch before `TAP_TIME` is over; then add it, and the tests pass
- [x] 3.2 Use `windows::messages::MessageThread` from `prepare-for-windows`, which has tests for the order of posted messages, a setup that fails, and its end. Write failing tests with a pretended hook: it is there from a touch until a tap would have clicked, goes at once where the driver hides taps, goes with the thread, goes by itself after two seconds if odial hangs, is there for a tap that is over at once, and is tried again if it cannot be set. Then add `windows::pointer`, and they pass
- [x] 3.3 Add the hook and connect it to `Effect::HoldPointer`. No test in `cargo test` sets a real hook, because a broken one would freeze the mouse. Write `examples/windows_desktop.rs`, which holds the pointer for five seconds on request and sends a wheel step and a middle click in that time
- [ ] 3.4 On the laptop, with the owner and `windows_desktop hold`, which was never run: touchpad and an external mouse stand still, wheel and click arrive, the pointer moves again after five seconds, and at once if the example is ended in the Task Manager *(not tried; moved to docs/windows-trials.md, with the real programs instead of the example)*

## 4. Active window

- [x] 4.1 Write failing tests for `describe`: Firefox with an id, a program without one, an app in a frame, a frame whose app is not there yet, a window of the File Explorer, the desktop, both taskbars, a missing executable, and `odial-settings.exe` in the own and in another folder with other case; then add it. One of them loads `match = ["firefox"]` with `Config::parse` and expects its menu
- [x] 4.2 Write a failing test that makes an invisible window with a title and an application id and reads both and the own program from it; then add the reading, and it passes on Windows
- [x] 4.3 Follow the active window with the events and let the example print it
- [ ] 4.4 On the laptop, `windows_desktop watch` shows, each once and correctly: Firefox, a changed tab, Windows Settings, a Store app that is just starting, a program of the administrator, the File Explorer, desktop, taskbar, and `odial-settings` with the window before. An idle example uses less than a second of processor time in ten minutes *(partly done: in the owner's use the dial had the menus of the active programs, and a running odial that nobody touched took 0.5 seconds of processor time in ten minutes. The list of windows: not tried; moved to docs/windows-trials.md)*

## 5. Who is at the screen

- [x] 5.1 Write failing tests for the pure decision: at the screen, another session there, nobody there, locked, unknown, a covered desktop, a screen saver, a remote session; then add it, and the tests pass
- [x] 5.2 Write failing tests for `presence` with a simulated station and paused time: news arrive at once, a change without news is noticed after two seconds even if `changed` is dropped every 10 ms, and an error of the station counts as away; then add it, and the tests pass
- [x] 5.3 Read the real station and its news, and let the example print them
- [ ] 5.4 On the laptop: locking with Win + L, waiting at the picture and at the password field, unlocking, a prompt for an administrator, "Switch user" after Ctrl + Alt + Del, and a second account if the owner has one. If the lock is only noticed at the password field, correct design.md and add the missing sign *(partly done: once Windows covered the desktop for two seconds in the owner's use. The dial paused, and was on again afterwards. The rest: not tried; moved to docs/windows-trials.md)*

## 6. Dial of ASUS

- [x] 6.1 Write failing tests for the answer of a simulated service manager: all states of the service, missing, and access refused; the reason names the service. Then add `windows::asus`, and the tests pass
- [x] 6.2 Write failing tests for `operate` with the Windows presence and simulated services: started while ASUS runs (no effect, no `arrive`), a service that starts while the dial is on (dial off once, and the light too if odial switches it), a touch before that was noticed, and one that stops (`arrive`, then a swipe switches the dial on). Then combine both, and the tests pass
- [x] 6.3 Ask the real service manager. Tests: a service with a made-up name is missing, and `RpcSs`, which always runs, is running
- [ ] 6.4 On the laptop, after asking the owner, because it needs an administrator: start and stop `ASUSDialService`; the example names it within three seconds. With it stopped and `AsusDial.exe` still running, a swipe and a turn make nothing of ASUS appear. Afterwards the service is as before *(not tried; moved to docs/windows-trials.md)*
- [x] 6.5 Write failing tests in `tests/dial.rs` for `Dial::follow`: on and off, the icon held and swiped without effect, no idle time, switched off during a turn, and back to its own gestures with `None`. Then ones for `operate`: on at the start, on again after a pause, a change during a pause, and nothing for the light. Then add both; all tests pass on both systems, and those for Linux are unchanged
- [x] 6.6 Write failing tests for reading the state from a key below `HKEY_CURRENT_USER` that the test makes and removes: on, off, a change that arrives, `DIAL` at 0, a missing value, and a key that is missing, removed or added again. Then add the thread; they pass, and it ends within a second
- [ ] 6.7 On the laptop, `windows_desktop watch` prints each swipe, and the light agrees. After a restart and after sleep, `DIAL_PARAM_07` agrees with the light *(partly done: the log of the real odial has each swipe of the owner, switched by the driver. The light after a restart and after sleep: not tried; moved to docs/windows-trials.md)*

## 7. Together with the touches

Needs `read-windows-touchpad`. If that is not finished, wait with this group.

- [ ] 7.1 On the laptop, with `ASUSDialService` stopped after asking the owner, and once more with odial's dial on and that of the driver off, for which the example needs an option that starts it so: a full circle leaves the pointer where it was; 20 taps on the centre and 20 taps at the edge of odial's dial click nothing, because the area where the driver of ASUS hides taps is its own; a palm that rests on the dial while another mouse is used, see decision 1; a press that begins beside the dial and ends on it leaves no button down; a function with `BTN_MIDDLE` clicks once; beside the dial the pointer moves as without odial; ending odial in the Task Manager during a touch frees it; locking, a prompt for an administrator and `ASUSDialService` switch odial's dial off, and it is on again afterwards if the light is *(not tried; moved to docs/windows-trials.md. Without the part with the driver's dial off: odial's dial is only on together with it)*
- [ ] 7.2 On the laptop: change to a program of the administrator and back while a finger turns the dial, with an external mouse for the way back. No key is down, the mouse moves, and the dial works. If the pointer stays held, write a failing test for reports that stop while a finger is down, and add that rule to the reader of the touches *(not tried; moved to docs/windows-trials.md. The rule for reports that stop is there already, with tests: a touch ends after 250 ms without one)*
- [ ] 7.3 (Written from the design. To be compared with 7.1 and 7.2.) Add the section "Windows (in development)" to the README: not usable without building it; programs of the administrator, and that odial does not ask for these rights; other mice standing still; the pause while locked and after a prompt; how to stop `ASUSDialService`, how to start it again, and why `AsusDialPadService` stays on; which settings have no effect with the driver of ASUS. Each sentence matches what 7.1 and 7.2 showed *(the README has all of it, now in the section "Windows". The comparison with the trials: not tried; moved to docs/windows-trials.md)*
- [x] 7.4 Update the stage in docs/features.md; its status is right

## 8. Checks and review

- [x] 8.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on Linux
- [x] 8.2 Independent review by a subagent done and findings resolved
