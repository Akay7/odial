# Proposal

## Why

The offer to add the app that was used last is a box in the menu for all other apps. It is easy to miss, and adding a game takes two pages: the offer, and then its name. This is the first thing that someone who comes from a game wants to do.

## What Changes

- The settings window asks in a dialog whether to add a menu for the app, when it opens or comes back after a click on the dial or a hold of its centre. The dialog has the name in it, so that one click is enough.
- **Not now**, or Escape, closes the dialog. It comes again after the next click or hold in an app without a menu.
- The box in the page and the page for the name go away.
- There is no question for the desktop of KDE itself, which would not be an app to most people.
- The dialogs have no shadow any more, because it made them darker with every small change in them.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: the dialog instead of the offer in the page.
- `daemon`: only the wording of a scenario.

## Impact

`window` and `main` in `odial-settings`, and the README. The configuration and `odial` do not change.
