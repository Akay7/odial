# Proposal

## Why

To use a function, the user has to open the menu and pick it first. For what is needed all the time, such as the volume, a held key is quicker: hold Shift and turn.

## What Changes

- A function that can be turned can have a key: Shift, Ctrl or Alt. While it is held, turning uses that function at once, whatever the dial shows. Letting it go brings back what was there before.
- A key of the menu for all other applications also works in applications with their own menu, unless that menu uses the key itself.
- The settings window offers the key for each function. None is set by default.
- odial asks KDE Plasma (6.6 or newer) or Windows whether one of these three keys is held. It gets no access to the keyboard, and does not ask if no function has a key. On other desktops, such functions only work from the menu.

Different from the Python driver on purpose: that one reads the keyboard itself, which takes the right to read everything that is typed.

## Capabilities

### New Capabilities

- `modifier-keys`: knowing whether Shift, Ctrl or Alt is held, and nothing else about the keyboard.

### Modified Capabilities

- `dial-gestures`: turning with a held key.
- `configuration`: the setting `modifier` of a function.
- `actions`: shortcuts while a key is held.
- `settings-window`: choosing the key of a function.

## Impact

`src/{config,skip,dial,daemon,display}.rs`, a new part of `platform`, the settings window, the README, docs/features.md, and a test in the virtual machine. On Linux, `odial` uses the crates `wayland-client` and `wayland-protocols-plasma`, which the settings window already brings in. This change builds on the version for Windows.
