# Proposal

## Why

A menu for an application starts empty, so the owner has to find out the shortcuts of every program first. No ready-made dial layouts for common Linux programs were found: ASUS has some for Adobe programs on Windows, the Surface Dial has general tools, and the Python project only has examples.

## What Changes

- Adding one of the known programs in the settings window fills its menu with fitting functions. They can be changed, moved and deleted like any others, and nothing is written before saving.
- The layouts are part of the program, in `settings/src/layouts.rs`.
- There are layouts for Firefox, Chrome and Chromium, Thunderbird, LibreOffice Writer, Calc and Impress, Shotcut, Kdenlive, Blender, GIMP, Krita, Inkscape, FreeCAD, Audacity, MuseScore, VLC, mpv, Okular, and Visual Studio Code with its open-source builds.
- Only shortcuts that the programs have by default are used, each looked up in the program's own files or source. Letters and digits are never used alone, because they could end up in a text.
- Keys of the number pad are shown as "Num +" instead of "Kpplus".

Not covered: menus that the user already has stay as they are, and programs that were not added keep the normal menu. Shortcuts that the user has changed in a program are not known to odial. Keys are pressed by their place on a US keyboard, as before, so some functions need other keys on a German one, for example. Zoom does nothing in Audacity 4.0.1, the only version without the keys that all others have. darktable was looked at and left out: in its darkroom only undo has safe default keys.

Different from the Python driver on purpose: there, examples have to be copied into a file.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: what an added application starts with.

## Impact

Only `settings/`. No new dependencies, and nothing changes in `odial` and `odial-display`.
