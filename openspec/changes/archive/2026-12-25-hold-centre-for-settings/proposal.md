# Proposal

## Why

The settings open with a click on the dial on the screen. In many games there is no pointer to click with, and an app can have the picture switched off, so that there is nothing to click on. These are the apps that need a menu of their own most.

Also, while a settings window is open behind a full-screen window, the dial can be behind that window, too.

## What Changes

- Holding a finger on the centre of the dial for a second opens the settings, or brings an open window to the front. It does the same as a click on the dial, whether the dial is on the screen or not.
- A shorter press works as before. **BREAKING** for a press of more than a second, which did the same as a short one.
- On KDE Plasma, the dial is above a full-screen window also while the settings are open behind it.

Different from the Python driver on purpose: it has no settings window, and a long press is a press there.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: holding the centre.
- `daemon`: odial starts the settings.
- `display-feed`: whether another window than the settings is active.
- `on-screen-dial`: the dial above full-screen windows.

## Impact

`dial`, `daemon`, `display` and `kde` in `odial`; `overlay` and `message` in `odial-display`. The code that starts the settings moves from `odial-display` to the library of `odial`, which both use. The configuration does not change.
