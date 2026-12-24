# Proposal

## Why

A click on the dial opens the settings, but takes the dial off the screen. It also leaves after a few seconds without a touch. So the user cannot see the menu that they are changing. And because the settings window is then the active one, the dial changes to the menu for all other applications.

## What Changes

- While a settings window is open, the dial does not hide or switch off by itself. The user can still close it and switch it off.
- A click on the dial opens the settings and leaves the dial where it is.
- While the user works in the settings window, that window is above the dial where they overlap.
- The settings window does not count as the active window: the dial keeps the functions of the window used before, such as Firefox.

This follows `reload-configuration`. Until then, saving still restarts odial and switches the dial off.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: no hiding or idle switch-off while the settings are open.
- `active-window`: the settings window is left out, and is above the dial while it is active.
- `on-screen-dial`: a click leaves the dial on the screen, and the settings can cover it.
- `display-feed`: the number of touches in messages is no longer needed.

## Impact

`dial`, `daemon`, `kde` with its KWin script, `display`, and `overlay`, `message` and `settings` in `odial-display`. The README. The configuration stays the same.
