# Proposal

## Why

Functions depend on the active application, and the pointer must not move while a finger turns the dial. On Wayland only the compositor can do both.

## What Changes

- Follow KWin's active window.
- Switch the touchpad off in KWin during dial touches, and always switch it on again.

Different from the Python driver on purpose:

- One D-Bus connection replaces starting `qdbus` for every change.
- A touchpad that the user switched off stays off.
- If odial dies while holding the pointer, the next start gives the touchpad back. KWin saves the setting, so it would otherwise stay off even after a reboot.
- Window tracking continues after KWin restarts.

## Capabilities

### New Capabilities

- `active-window`: which window the functions follow on KDE Plasma.
- `pointer-hold`: keeping the pointer still without ever losing the touchpad.

### Modified Capabilities

## Impact

New `kde` module. New dependency: `zbus`. odial owns the bus name `org.odial.Daemon`, loads a KWin script while it runs, and keeps a marker file in the user's state directory while it holds the pointer.
