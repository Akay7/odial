# Proposal

## Why

Version 0.4.0 opens the settings when the user holds the centre of the dial, lets the dial go while the settings are minimised, and asks whether to add the app that was used last. These were made and described for Linux. On Windows, two parts are missing:

- Windows only lets a program that was just used bring a window to the front. A finger on the touchpad does not count, so a settings window that is already open can stay behind the others.
- odial does not know whether the settings are minimised, so the dial stays on the screen.

## What Changes

- On Windows, holding the centre brings an open settings window to the front, also if it is minimised.
- On Windows, the dial leaves the screen as usual while all settings windows are minimised.
- The specs say what adding the current app does on Windows: it saves the whole name of the program, and does not ask for the desktop, the taskbar, or the Start menu.
- The README no longer names only KDE Plasma for this.

Different from the Python driver on purpose: it has no settings window, and does not run on Windows.

## Capabilities

### New Capabilities

### Modified Capabilities

- `daemon`: bringing the settings to the front from the touchpad on Windows.
- `active-window`: hidden settings also on Windows.
- `settings-window`: adding the current app on Windows.

## Impact

`src/windows/{settings,window,events,output,started}.rs`, tests, the README and docs/features.md. No setting and no message between the programs changes.
