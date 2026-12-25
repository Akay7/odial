# Tasks

"On the laptop" means the PX13 with Windows, with the owner, with `ASUSDialService` stopped after asking and the dial of the driver of ASUS off at the start. Afterwards the service is as before. Everything else also runs on GitHub. `cargo test` must not press keys, change the brightness or need a touchpad.

Before starting, read the table "Tried on the PX13" in the design of `prepare-for-windows`, and correct design.md where an answer is not the expected one.

## 1. From contacts to touches

- [ ] 1.1 Let the cases of `tests/touch.rs` that are about fingers run for any tracker, and see them fail for `ContactTracker`; then add it in `contacts`, until they pass for both trackers on Linux and for the new one on Windows
- [ ] 1.2 Write a failing test for a finger that is marked as not meant from start to end, and for one that gets or loses the mark; then let `ContactTracker` follow them like any other, until they pass
- [ ] 1.3 Write failing tests for a finger that is down at the start, lost reports, silence during and without a touch, and a contact that is missing without a lift; then implement them, until they pass
- [ ] 1.4 Write failing tests for `Frames`: one report, two reports, an incomplete frame, a count of zero, a scan time that starts again; then add it, until they pass

## 2. Reading the touchpad

- [ ] 2.1 On the laptop: let the example of stage 1 save the description of the reports and, for at most ten seconds, the reports with their times, and set the fields on page 0xFF01 to zero. Record a swipe, a turn to the right, a finger that rests for two seconds, and two fingers. The files are in `tests/windows`, and design.md says whether a resting finger keeps sending
- [ ] 2.2 Write failing tests for choosing the touchpad: the PX13 among its other collections, the touchscreen, a touchpad of another maker, small letters, no device; then add `find` with the shared list of makers, until they pass there and in `tests/hardware.rs`
- [ ] 2.3 Write a failing test that replays the recordings through `Dial` with the layout of the PX13: the swipe switches it on, the turn steps to the right, the resting finger stays one touch, two fingers do nothing. Then read reports with `HidP_*`, until it passes
- [ ] 2.4 Write failing tests for the age of a message, also when the clock starts again, and for ending the thread when the reader is dropped; then add `TouchReader`, until they pass
- [ ] 2.5 On the laptop: the example uses `find` and `TouchReader`. It prints touches while another program is active, and again after the computer slept. Note in design.md whether Windows removed the touchpad during sleep, and whether it sends anything while it is switched off in the settings of Windows
- [ ] 2.6 Say in the design rules of AGENTS.md what is different on Windows: nothing to grant, `[layout]` first, and tests that leave keys and brightness alone; all three are there, and the boundary described there still fits

## 3. Light, keys and scrolling

- [ ] 3.1 Write a failing test for the length and content of the light reports, then add `Light`; on the laptop, the example switches the light on and off
- [ ] 3.2 Write failing tests for the events of a shortcut: order, release in reverse, arrows and other extended keys, media keys, mouse buttons, the mark, a key without a match that keeps the others from being sent, and from the code of each key back to the key; then add the table, until they pass
- [ ] 3.3 Write a failing test that asks Windows (`MapVirtualKeyExW`) for the meaning of every scan code in the table that the US layout has, and for `KEY_LEFTBRACE` with the German one, which gives "ü"; correct the table until it passes
- [ ] 3.4 Write failing tests for scrolling, and for `offer` naming each key without a match once; then add `Output` with `SendInput`, until they pass
- [ ] 3.5 On the laptop: the example sends keys to a text field with the US and the German layout, Shift with an arrow while Num Lock is on, the volume, a middle click and two wheel steps; all arrive as in the spec

## 4. Commands

- [ ] 4.1 Write failing tests for commands on Windows: runs without being waited for, has no input and no visible console, failure in the log, quotes and spaces, `odial --version` by name; then add `shell`, until they pass
- [ ] 4.2 Write failing tests for `output::read`: the output, a failure, and a slow command that is stopped with its children; then move the code from `display` for Linux and add the job object for Windows, until they pass and `tests/display.rs` still does on Linux
- [ ] 4.3 On the laptop: `start calc` from the example opens the calculator in front of the active window, without a black window

## 5. Values and defaults

- [ ] 5.1 Write failing tests for the steps of the brightness with a simulated screen: up, down, both ends, many steps at once, a change by someone else after a pause, no screen; then add the thread, until they pass
- [ ] 5.2 Write failing tests for `odial --value`: an unknown name, and either a number from 0 to 100 or status 1 with a reason, also with a mistake in the configuration; then add it with Core Audio and WMI, until they pass. `odial --help` on Linux is unchanged
- [ ] 5.3 On the laptop: both values equal those of Windows at 0, 45 and 100. Many quick steps of the brightness end at the right value, and `odial --value brightness` says the same right after
- [ ] 5.4 Write failing tests that both default files are valid on both systems and have the same titles, order, actions, thresholds, units and settings; then add `config/default-windows.toml` with comments for Windows, until they pass

## 6. All together

- [ ] 6.1 Let the example run `daemon::operate` with this touchpad, light and output and with a `Presence` that always says yes. On the laptop: swipe on, scroll, volume, brightness, back, and off; the light follows. The driver of ASUS switches with the same swipe; `follow-windows-desktop` joins both
- [ ] 6.2 Set the stage in docs/features.md to done, and note there that odial acts from the next stage on

## 7. Checks and review

- [ ] 7.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on Linux
- [ ] 7.2 Independent review by a subagent done and findings resolved
