# Proposal

## Why

A program that is installed more than once is offered more than once in the settings window. On the owner's laptop, Blender 5.1, 5.2 and 5.3 are three entries, although their windows have the same class and odial cannot tell them apart.

## What Changes

- The window offers such a program once, and its menu applies to all installed versions.
- Entries belong together if they have the same name, or if they share a window class and their names begin with the same word.
- The entry has the words that the names of all versions share, such as "Blender" or "LibreOffice Writer".
- Only the window classes that are needed are saved: "Blender" covers "blender-5.1" as well, and the next version too.

Menus that are already in the file stay as they are. If one was made for only one of two packages, it keeps applying to that one; removing the app and adding it again covers both.

Different from the Python driver on purpose: that one has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: how installed programs are offered.

## Impact

Only `settings/`.
