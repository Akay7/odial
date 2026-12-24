# Proposal

## Why

Choosing an app in the settings window leaves the search, so whoever wants to add several apps has to search from the start each time. It also cannot be seen which programs come with a ready-made menu.

## What Changes

- Choosing an app adds it and stays in the search. The app is marked "Added" there and appears in the list of apps.
- After opening an app and coming back with **Add app**, the search has the same text and the same scroll position as before.
- A switch limits the search to apps with a ready-made menu.
- The search has no **Cancel** any more: there is nothing to cancel, and a click on an app leaves it.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: adding applications.

## Impact

`window` and `document` in `odial-settings`, and the README.
