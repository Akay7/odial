# Proposal

## Why

A click on the dial does nothing while the settings window is open. If that window is minimised or behind others, it looks as if the click were lost.

## What Changes

- On KDE Plasma, a click on the dial brings an open settings window to the front and makes it the active one, also if it was minimised.
- That window then shows the menu for the app that the user was in, as when it opens. Changes that are not saved stay.
- There is still never a second window from a click.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `on-screen-dial`: a click while the settings window is open.
- `settings-window`: the menu it shows after such a click.

## Impact

`settings` in `odial-display`, `kde` in the library, `main` in `odial-settings`, and the system tests.
