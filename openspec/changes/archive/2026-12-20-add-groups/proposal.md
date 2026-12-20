# Proposal

## Why

A menu with many functions has small slices, and programs to start take the place of what is turned often. On Windows, ASUS lets the user put functions into a group: pressing the group shows its functions on the ring.

## What Changes

- A function in the configuration can have functions of its own. It is a group then.
- Pressing the centre on a highlighted group shows its functions. With nothing highlighted there, the centre goes back to the main menu.
- The settings window adds, renames, fills, moves and deletes groups.
- A group cannot contain another group.

The Python driver has no groups. ASUS does not describe how to leave one; going back one step at a time is what odial already does with an open function.

## Capabilities

### New Capabilities

### Modified Capabilities

- `configuration`: functions with functions of their own, and what they must not have.
- `dial-gestures`: entering and leaving a group.
- `display-feed`: the menu that is sent can be that of a group.
- `settings-window`: editing groups.

## Impact

`config`, `dial`, `display`, `output` (the virtual device offers the keys used in groups), the settings window, the README and the default configuration's comments. Existing configurations stay valid and behave the same. The messages to the display stay the same, so `odial-display` does not change.
