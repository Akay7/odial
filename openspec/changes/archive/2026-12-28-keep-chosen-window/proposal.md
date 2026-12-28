# Proposal

## Why

The checks for the tag of 0.5.0 failed in a test that had passed until then: a settings window was in front of the one that had been raised. Repeating the test on GitHub with notes about every change of the window in front showed the same in all 96 failed runs of 225. It is a fault of the window, not of the test.

Windows shows a new window in front, except after a touch on the dial, because a touch gives no program the right to do that. So a new settings window looks whether it is in front, and raises itself if not. It does so once it is drawn, which takes about 100 ms after it has come to the front, and more on a busy computer. If the user has clicked on another window by then, the settings take that for the case with the touch, and come back in front of what the user has chosen. They try it for up to a second.

## What Changes

- A new settings window that has been in front does not raise itself any more. One that Windows has kept behind still does.
- About twenty more tests, and another step of this one, get rid of what could make them fail although odial works. One of them depended on how the letter of the drive is written, and all others on how busy the computer is.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: when a new window comes to the front.

## Impact

A new module `settings/src/windows/front.rs`, `only.rs` and `window.rs` there, and tests. The other tests that are corrected are in `program.rs` and `windows_desktop.rs` of `settings/tests`, and in `windows_touchpad.rs`, `supervisor.rs`, `windows_brightness.rs`, `window.rs`, `opener.rs`, `commands.rs`, `asus.rs`, `link.rs`, `pipe.rs` and `display.rs` of `tests`, and in `feed.rs` and `window.rs` of `display/tests`. For some of them, `src/opener.rs` lets the test say how it waits, and `src/display.rs` how long a value may take. On Linux nothing changes: there, the window does not raise itself.
