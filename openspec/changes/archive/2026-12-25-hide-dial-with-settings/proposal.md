# Proposal

## Why

The dial stays on the screen as long as a settings window is open, so that its menu can be tried. If that window is minimised, nobody works in it, but the dial still stays, over whatever the user does next.

## What Changes

- While every settings window is minimised, the dial leaves the screen and switches off after the usual times, counted from the last touch or from the moment of minimising, whichever is later.
- When a settings window is shown again, the dial stays as before.
- A settings window that is only behind or beside others still keeps the dial, because the menus are tried there.
- Without KDE, nothing changes: odial does not learn there whether a window is minimised.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: the dial only stays while a settings window is not hidden.
- `active-window`: the KWin script tells whether the settings are hidden.

## Impact

The script and the D-Bus interface in `kde`, `Active` in `config`, the loop in `daemon`, and the README. The display and the settings window do not change.
