# Proposal

## Why

On Windows, menus can only be changed in the file so far. The window **Dial settings** shall work there as on Linux and look like a part of Windows 11.

## What Changes

This is stage 6 of the seven in `prepare-for-windows`. It follows `show-dial-on-windows`, and also needs stages 3 and 4. On Windows:

- The window has the native look of Windows 11: light or dark mode, accent colour, font, controls and title bar. It follows changes at once. It has no styles of its own; styles are only about the dial.
- It uses words of Windows, such as "Win" and "Don't save", and offers **Windows colours** for the dial.
- It offers the programs of the Start menu. Known ones get their ready-made menu, with their shortcuts on Windows.
- There is one window. The Start menu and a click on the dial bring it to the front. While active, it is above the dial.
- Saving also starts odial if it does not run.
- If the dial of ASUS keeps odial from working, the window says so.

Shortcuts that Windows keeps for itself, such as Win + Tab, cannot be recorded, only written into the file.

Nothing changes on Linux. The Python driver only supports Linux.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: look, words, programs, shortcuts, saving and one window on Windows. What happens after saving on Linux is only described more precisely.
- `active-window`: the window above the dial.
- `configuration`: whole names in `match`.
- `on-screen-dial`: a click on the dial raises the window.
- `asus-dial`, from `follow-windows-desktop`: telling the user.

## Impact

`settings/`: new files for Windows, `colours`, `window`, `keys`, `layouts`, `presets`, `main`. `display/`: opening the settings, and the order of windows. A small module in `odial` that finds the window. More features of the crate `windows`. README and docs/features.md.
