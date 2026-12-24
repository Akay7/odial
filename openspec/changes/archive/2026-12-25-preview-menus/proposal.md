# Proposal

## Why

The settings window always opens on the menu for all other apps, and the dial beside it shows neither the app that the user picks there nor a change before it is saved. The owner wants to see on the dial what they are doing in the window.

## What Changes

- The settings window opens on the menu of the app that was used last. If that app has no menu of its own, it is the menu for all other apps, as today.
- While the settings window is the active one, the dial has the menu that is chosen in it.
- Changes to menus are on the dial at once, before they are saved. The dial also works with them, so they can be tried.
- **Save** still writes the file. Closing without saving puts the dial back to what the file says.
- A menu that odial cannot use yet, such as a new group without functions, is not shown until it can.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: the menu it opens on, and the preview.
- `active-window`: what the dial shows while the settings window is active.
- `daemon`: a preview from the settings window.

## Impact

`kde`, `setup`, `daemon` and `main` in odial, `window` and `main` in `odial-settings`, the README and the system tests. The file format stays the same.
