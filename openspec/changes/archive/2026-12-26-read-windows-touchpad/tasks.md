# Tasks

"On the laptop" means the PX13 with Windows, with the owner, with `ASUSDialService` stopped after asking and the dial of the driver of ASUS off at the start. Afterwards the service is as before. Everything else can also run on GitHub, which has no job for Windows yet (task 3.4 of `prepare-for-windows`). `cargo test` must not press keys, change the brightness or need a touchpad.

Before starting, read the table "Tried on the PX13" in the design of `prepare-for-windows`, and correct design.md where an answer is not the expected one.

## 1. From contacts to touches

- [x] 1.1 Let the cases of `tests/touch.rs` that are about fingers run for any tracker, and see them fail for `ContactTracker`; then add it in `contacts`, until they pass for the new one on Windows
- [x] 1.5 On Linux: `tests/touch.rs` passes for both trackers
- [x] 1.2 Write a failing test for a finger that is marked as not meant from start to end, and for one that gets or loses the mark; then let `ContactTracker` follow them like any other, until they pass
- [x] 1.3 Write failing tests for a finger that is down at the start, lost reports, silence during and without a touch, and a contact that is missing without a lift; then implement them, until they pass
- [x] 1.4 Write failing tests for `Frames`: one report, two reports, an incomplete frame, a count of zero, a scan time that starts again; then add it, until they pass

## 2. Reading the touchpad

- [x] 2.1 Save the description of the reports of the PX13 in `tests/windows`. It can be read without a finger. Make reports by hand from it for a swipe, a turn to the right, a finger that rests for two seconds, and two fingers, and say there that they are not recorded
- [ ] 2.7 On the laptop, with a finger: `examples/windows_dial.rs` records the reports with their times for at most ten seconds, with the fields on page 0xFF01 set to zero. Record the same four touches, replay them in the test of 2.3, and say in design.md whether the reports made by hand were right *(not tried; dropped: the owner has used the whole dial with real reports, and the log has its swipes, its turns, and a finger that rested for two seconds. The reports in the tests stay made by hand)*
- [x] 2.2 Write failing tests for choosing the touchpad: the PX13 among its other collections, the touchscreen, a touchpad of another maker, small letters, no device; then add `choose` with the shared list of makers, until they pass
- [x] 2.8 On Linux: `tests/hardware.rs` passes, because the list of makers has moved
- [x] 2.3 Write a failing test that replays the reports of 2.1 through `Dial` with the layout of the PX13: the swipe switches it on, the turn steps to the right, the resting finger stays one touch, two fingers do nothing. Then read reports with `HidP_*`, until it passes
- [x] 2.4 Write failing tests for the age of a message, also when the clock starts again, and for ending the thread when the reader is dropped; then add `TouchReader`, until they pass
- [ ] 2.5 On the laptop: the example prints touches while another program is active, and again after the computer slept. Note in design.md whether Windows removed the touchpad during sleep, and whether it sends anything while it is switched off in the settings of Windows *(partly done: on 26 December, odial got touches while other programs were active, and also after the laptop had slept for four minutes, without a new start. So Windows did not remove the touchpad. Open is the touchpad that is switched off: not tried; moved to docs/windows-trials.md)*
- [x] 2.6 Say in the design rules of AGENTS.md what is different on Windows: nothing to grant, `[layout]` first, and tests that leave keys and brightness alone; all three are there, and the boundary described there still fits

## 3. Light, keys and scrolling

- [x] 3.1 Write a failing test for the length and content of the light reports, then add `Light`
- [ ] 3.6 On the laptop: the example switches the light on and off *(not tried; dropped: on this laptop the driver of ASUS switches the light, and odial leaves it alone. That these reports switch it was seen in `prepare-for-windows`)*
- [x] 3.2 Write failing tests for the events of a shortcut: order, release in reverse, arrows and other extended keys, media keys, mouse buttons, the mark, a key without a match that keeps the others from being sent, and from the code of each key back to the key; then add the table, until they pass
- [x] 3.3 Write a failing test that asks the layouts of Windows for the meaning of every scan code in the table that the US layout has, and for `KEY_LEFTBRACE` with the German one, which gives "ü"; correct the table until it passes
- [x] 3.4 Write failing tests for scrolling, and for `offer` naming each key without a match once; then add `Output` with `SendInput`, until they pass
- [ ] 3.5 On the laptop: the example sends keys to a text field with the US and the German layout, Shift with an arrow while Num Lock is on, the volume, a middle click and two wheel steps; all arrive as in the spec *(partly done: volume, scrolling, and Ctrl with Page Up and with the plus of the number pad came from the dial in the owner's use. The rest: not tried; moved to docs/windows-trials.md)*

- [ ] 3.7 On the laptop: hold Ctrl on the keyboard while the example sends `["KEY_LEFTCTRL", "KEY_Z"]`, and then press another key. Note in design.md whether that key still comes with Ctrl *(not tried; dropped: `add-modifier-keys`, on a branch of its own, leaves out the keys that are held, and has this trial)*

## 4. Commands

- [x] 4.1 Write failing tests for commands on Windows: runs without being waited for, has no input and no visible console, failure in the log, quotes and spaces, `odial --version` by name; then add `shell`, until they pass
- [x] 4.2 Write failing tests for `output::read`: the output, a failure, and a slow command that is stopped with its children; then add the job object for Windows, until they pass there
- [x] 4.4 On Linux: `tests/commands.rs`, `tests/hardware.rs` and `tests/display.rs` pass. They did on GitHub for e47d1f7, but the review has changed the first and the last since then *(all of them passed on GitHub for f97664e, run 51943839924)*
- [ ] 4.3 On the laptop: `start calc` from the example opens the calculator in front of the active window, without a black window *(not tried; moved to docs/windows-trials.md)*

## 5. Values and defaults

- [x] 5.1 Write failing tests for the steps of the brightness with a simulated screen: up, down, both ends, many steps at once, a change by someone else after a pause, no screen; then add the thread, until they pass
- [x] 5.2 Write failing tests for `odial --value`: an unknown name, and either a number from 0 to 100 or status 1 with a reason, also with a mistake in the configuration; then add it with Core Audio and WMI, until they pass
- [x] 5.5 On Linux: `odial --help` is unchanged, and `tests/value.rs` passes
- [ ] 5.3 On the laptop: both values equal those of Windows at 0, 45 and 100. Many quick steps of the brightness end at the right value, and `odial --value brightness` says the same right after *(partly done: the owner has turned both from 0 to 100. The comparison with the numbers of Windows: not tried; moved to docs/windows-trials.md)*
- [x] 5.4 Write failing tests that both default files are valid on both systems and have the same titles, order, actions, units and settings, and the same thresholds without a value; then add `config/default-windows.toml` with comments for Windows, until they pass

## 6. All together

- [x] 6.1 Let the example run `daemon::operate` with this touchpad, light and output and with a `Presence` that always says yes. It is compiled, but was not run, because it acts on the desktop
- [x] 6.3 On the laptop, with `examples/windows_dial.rs dial`: swipe on, scroll, volume, brightness, back, and off; the light follows. The driver of ASUS switches with the same swipe; `follow-windows-desktop` joins both *(done with the real programs instead of the example: the owner used all of this on 26 December, and the log had it. The driver switches the light with the same swipe)*
- [x] 6.2 Set the stage in docs/features.md to done, and note there that odial acts from the next stage on

## 7. Checks and review

- [x] 7.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on Windows, also for the target of Linux where that is possible
- [x] 7.3 The same on Linux, and `tests/vm/run.sh`. All of it passed on GitHub for e47d1f7, with 496 tests; once more with the changes of the review *(all of it passed on GitHub for f97664e, run 51943839924, with 635 tests)*
- [x] 7.2 Independent review by a subagent done and findings resolved
