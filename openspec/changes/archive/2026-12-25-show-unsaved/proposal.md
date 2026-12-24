# Proposal

## Why

The dial shows changes to menus before they are saved, so it no longer tells what is saved. The settings window only shows it by whether **Save** can be clicked.

## What Changes

- Apps whose menu has changes that are not saved get a dot in the list, and so does the tab **Apps** as long as there are any.
- New and changed functions are marked "Not saved".
- Beside **Save**, the window names the menus that are not saved, also those of apps that were removed.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: what is not saved.

## Impact

`document` and `window` in `odial-settings`, and the README.
