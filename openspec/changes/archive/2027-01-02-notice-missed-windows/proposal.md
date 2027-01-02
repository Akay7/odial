# Proposal

## Why

The dial can have the menu of the wrong program on Windows. odial waits for Windows to tell that another window has come to the front, but Windows does not always do that. The new tests with a virtual touchpad on GitHub (Windows Server 2025) have found it: the first click on an open folder was not told in 3 of 3 cases, the first one on the taskbar in 5 of 8, and a newly opened folder in 2 of 15. Another program that listened at the same time was not told either. odial then keeps the menu of the program before until the next window that Windows tells about.

## What Changes

- On Windows, odial also looks for itself which window is in front whenever a finger lands on the touchpad, before the touch does anything.
- On both systems, news about the active window that came before a touch counts for that touch. Until now, chance decided if both were waiting.

The Python driver has no version for Windows, so there is nothing to differ from.

## Capabilities

### Modified Capabilities

- `active-window`: how odial learns of the active window on Windows.
- `daemon`: the order of a touch and news about the window.

## Impact

`src/daemon.rs`, `src/windows/{window,touchpad,devices,desktop}.rs`, `src/linux/devices.rs` (only the call), `src/main.rs` and their tests. No new crates, rights or settings.
