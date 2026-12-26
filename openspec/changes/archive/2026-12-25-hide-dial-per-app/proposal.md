# Proposal

## Why

Some programs show themselves what the dial changes. A game, for example, shows the weapon that is chosen with the mouse wheel. The picture of the dial is only in the way there, but it can only be switched off for all programs.

## What Changes

- `show = false` in an `[[app]]` entry keeps the picture of the dial off the screen for that app. The dial on the touchpad, its light and its functions work as before.
- The settings window has a switch for it in the menu of each app.

Holding the weapon wheel of a game open and choosing by direction is not part of this change.

Different from the Python driver on purpose: it can only switch the picture off for all programs.

## Capabilities

### New Capabilities

### Modified Capabilities

- `configuration`: `show` of an application.
- `display-feed`: nothing is shown for such an application.
- `settings-window`: the switch.

## Impact

`config` and `display` in `odial`, `document` and `window` in `odial-settings`, `config/default.toml` and the README. `odial-display` does not change.
