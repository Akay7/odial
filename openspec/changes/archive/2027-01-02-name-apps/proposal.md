# Proposal

## Why

If an app is not found among the installed programs, the settings suggest the title of its window as its name. For Blender from the Store, that was "(Unsaved) — Blender 5.3.1", which looks as if odial had something to save. Afterwards, the name can only be changed in the file. The owner wants a better name, and to be able to change it.

## What Changes

- The page of an app has a button **Rename**, like that of a group, on both systems. It changes `name` in the file and nothing else.
- From a title with several parts, such as "(Unsaved) — Blender 5.3.1", the settings suggest the part with the name of the program, without its version: "Blender". Other titles, such as those of games, are suggested as they are.
- Names from the Start menu lose the same endings: "Krita (x64)" is "Krita".
- The title of a menu is only the name, and not "The menu for ...". Everything else about it is a comment in smaller, paler text. The question for a new app shows the title of its window as such a comment, below the name.
- An app that got another name is marked as not saved under its new name, and not as removed and added.

Names that are already in a file stay as they are until the user changes them. The Python driver has no settings window, so nothing differs from it here.

## Capabilities

### Modified Capabilities

- `settings-window`: renaming an app, and the name that is suggested.

## Impact

`settings/src/applications.rs`, `settings/src/document.rs` and `settings/src/window.rs`, README.md, docs/features.md. No new settings or crates.
