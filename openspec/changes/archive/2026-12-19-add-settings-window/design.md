# Design

## Window library: iced

| Option | Why (not) |
|---|---|
| Kirigami | Needs KDE's libraries on every computer, and KDE's developer packages to build |
| Slint | Windows are written in a language of its own. Its free licence is GPL version 3 |
| egui | Does not report every key, and no difference between left and right, which recording a shortcut needs |
| **iced** | MIT, only Rust, reports the physical key, and can be tested and drawn without a screen |

It draws with the processor (`tiny-skia`), so no graphics driver is involved.

## Parts

- `document`: reads and changes the text of the configuration. Knows nothing about windows.
- `applications`: finds installed programs in `.desktop` files.
- `keys`: from a pressed key to the name in the configuration, and to a name for people.
- `presets`: the ready-made functions.
- `window`: state, messages and drawing.

## Changing the file

`toml_edit` changes only the entries that the user changed. Comments, other sections, and settings of a function that the window does not show (such as `threshold` or `value`) stay. Before writing, odial's own parser checks the whole text, so the window cannot save a file that odial refuses. The file is written beside the old one and then renamed, so that a full disk cannot destroy it.

The normal menu is only written if the user changes it. Until then, odial's built-in one applies and gets improvements with updates.

## Matching an application

A new entry matches the name of the `.desktop` file without its ending, which is what programs on Wayland should report as their class, and also `StartupWMClass` if it differs: some programs report that one instead.

## Making odial use it

After saving, the window runs `systemctl --user try-restart odial odial-display`. This does nothing if they do not run as services, and the window says so if it fails.

## Pressing keys

While recording, all keys go into the shortcut, and it ends when they are released. Escape belongs to shortcuts too, so a button cancels. Shortcuts that the desktop keeps for itself never arrive and can only be written into the file.

## Colours

KDE writes the colours of the chosen scheme into `~/.config/kdeglobals`. If it only names a scheme, the colours are in `color-schemes/<name>.colors` in the data folders. The toolkit's own styles derive everything from a few colours and look nothing like KDE, so each kind of control gets a style made from KDE's groups: `Window` behind everything, `View` for lists and fields, `Button`, and `Selection`. They are read when the window opens.

## Licence

Some libraries below `iced`, such as `winit`, are under the Apache License 2.0 alone, which does not fit version 2 of the GPL but does fit version 3. odial is therefore licensed under "version 2 or later", and a finished settings program can be passed on under version 3 or later.
