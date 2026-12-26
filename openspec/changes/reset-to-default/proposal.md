# Proposal

## Why

Whoever has tried different functions and keys in the settings cannot get back to what odial came with, except by removing an app and adding it again, or by editing the file. The owner asked for a button for it, wherever there is a default.

## What Changes

- The menu for all other apps, and that of an app with a ready-made menu, have the button **Reset to default**. It brings back the functions that the menu had at first. Functions that the user added there are removed.
- The page of a function with the name of a ready-made one has the same button. It brings back everything about this function, also its icon and its key.
- The button can only be clicked if something differs from the default. Without a default there is none.
- As with every other change, the file only changes with **Save**.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: going back to the default of a menu or a function.

## Impact

`settings/src/{document,layouts,window}.rs`, their tests, the README and docs/features.md.
