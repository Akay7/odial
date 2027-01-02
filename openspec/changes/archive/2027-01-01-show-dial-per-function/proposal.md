# Proposal

## Why

Whether the dial is on the screen can only be chosen for a whole app. In one app, both can be right: in Blender, the dial is in the way while the ring points in a radial menu, but it is wanted for the brush size and for the menu.

## What Changes

- A function can have `show = false`. While it is used, the dial is not on the screen. The menu of the app still is.
- The page for a function in the settings has a switch for that. It is on for new functions.
- The switches for an app and for all apps stay as they are. Where one of them is off, the dial is off for every function.

Different from the Python driver on purpose: it cannot do this.

## Capabilities

### Modified Capabilities

- `configuration`: the setting `show` of a function.
- `display-feed`: what the display is told while such a function is used.
- `settings-window`: the switch.
- `dial-gestures`: the centre after the dial has hidden.
- `radial-menu`: the dial stays away for such a function too.

## Impact

`src/{config,dial,display}.rs`, `settings/src/{document,window}.rs`, `tests/configs/current.toml`, the README, the comments in `config`, docs/features.md, and a test in the virtual machine. No new crates or rights.
