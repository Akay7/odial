# Proposal

## Why

An app can only get its own menu if the settings window finds it among the installed programs. Many games, AppImages and programs in Wine are not there, so users would have to find out the class of the window and edit the file.

odial already knows the window that was used last. The settings window can offer to add exactly that one, wherever it comes from.

## What Changes

- When the settings window opens, or comes back after a click on the dial, and the app used last has no menu of its own, the menu for all other apps offers to add it.
- An installed program is added as from the search. For any other one, the window asks for a name and suggests the title of its window.
- `name` in an `[[app]]` entry keeps that name. odial itself does not use it.
- A pattern that ends with a digit no longer fits in the middle of a longer number: `steam_app_123` is not found in `steam_app_1234`. **BREAKING** for a pattern such as `python3` that was meant to find `python311`.

An older odial refuses a file with `name`.

Different from the Python driver on purpose: it has no settings window, and its patterns also fit in the middle of a number.

## Capabilities

### New Capabilities

### Modified Capabilities

- `configuration`: `name` of an application, and patterns that end with a digit.
- `active-window`: the settings window can ask for the window that was used last.
- `settings-window`: the offer, the name, and showing it in the list.

## Impact

`config` and `preview` in `odial`; `document`, `applications`, `link` and `window` in `odial-settings`; `config/default.toml` and the README. `odial-display` does not change.
