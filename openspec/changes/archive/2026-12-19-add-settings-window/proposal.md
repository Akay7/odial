# Proposal

## Why

Each application can have its own dial menu, but only by editing a text file with key names such as `KEY_LEFTCTRL`. The owner wants a window for that.

## What Changes

- A new program, `odial-settings`, with the applications on the left and the functions of the chosen one on the right. "All other apps" stands for the normal menu.
- Applications are added from a list of the installed ones.
- Functions come from a ready-made list (Scroll, Volume, Brightness, Zoom, Undo and redo, Switch tab), or the user presses the keys for turning left and right, or enters a command. They can be changed, reordered and deleted.
- Saving writes `~/.config/odial/config.toml`, keeps everything in it that the window does not show, and makes odial use it at once.
- It appears among the desktop's programs.

Different from the Python driver on purpose: that one has no settings window, only files.

Not covered: the other settings, such as the position of the dial, stay in the file. Choosing a menu by application works only on KDE Plasma, as before.

## Capabilities

### New Capabilities

- `settings-window`: what can be changed in the window, and how it treats the file.

### Modified Capabilities

- `installation`: a third program, with an entry among the desktop's programs.

## Impact

New crate `settings/` in the workspace, with `iced` (window) and `toml_edit` (changes a file without losing its comments). `odial` and `odial-display` get no new dependencies. Nothing has to be installed besides the program.
