# Proposal

## Why

The settings window asks about unsaved changes in the bar at its bottom, with "Close without saving" and "Keep editing", and without a way to save. It also has red text on buttons. Programs of KDE do neither: they ask in a dialog with **Save**, **Discard** and **Cancel**, and the text of their buttons has the normal colour.

## What Changes

- Closing the window with unsaved changes opens a dialog in it, with the page behind it dimmed: "Do you want to save your changes or discard them?" **Save** finishes an open form, saves and closes. **Discard** closes. **Cancel** goes back. Enter and Escape work, too.
- The window stays open and says why if something cannot be saved.
- **Remove app** has the normal colour of a button.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: closing with changes that are not saved, and the appearance of buttons.

## Impact

`window`, `colours` and `main` in `odial-settings`.
