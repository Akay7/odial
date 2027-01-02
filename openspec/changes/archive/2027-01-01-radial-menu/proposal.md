# Proposal

## Why

Many games have a radial menu for weapons, items or buildings, and apps such as Blender have them for commands: hold a button, point in a direction, let go. The ring of the dial has the same shape. A test program showed that this works in games, with Tab and the cursor and with a gamepad.

## What Changes

- A function can be for a radial menu, instead of turning or pressing. A finger on the ring holds its button and points to where the finger is, and lifting picks the entry. The setting is called `wheel`.
- The user chooses for each app which key, mouse button or gamepad button opens the menu. They also choose how odial points: with the cursor at an exact place around the middle of the window, with the mouse for menus that open at the cursor and games that hide it (and back, if wanted), or with a stick of a virtual gamepad.
- This needs no picture of the dial, because the app shows its own menu.
- All of this is set up in the settings window, where a function can be for a radial menu besides turning or pressing, or in the file.

This works on KDE Plasma. On Windows, the log says that it does nothing.

Different from the Python driver on purpose: it has nothing like this.

## Capabilities

### New Capabilities

- `radial-menu`: holding a button and pointing with the ring, also as a gamepad.

### Modified Capabilities

- `configuration`: the setting `wheel` of a function.
- `active-window`: the place of the window.
- `settings-window`: setting up a radial menu.

## Impact

`src/{config,skip,dial,daemon,output,main}.rs`, `src/linux/{devices,output,kde,desktop}.rs`, `src/windows/output.rs`, `settings/src/{document,window}.rs`, the README, docs/features.md, `tests/configs/current.toml`, and a test in the virtual machine. No new crates or rights.
