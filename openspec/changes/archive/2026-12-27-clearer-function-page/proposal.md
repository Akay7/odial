# Proposal

## Why

At the end of the page for a function are **Done** and **Cancel**, right below the keys None, Shift, Ctrl and Alt. All of them are buttons of the same shape, and both Done and the chosen key are filled with the accent colour. The owner took Done for one more key, and could not tell what it does.

## What Changes

- The keys are round choices, like "Turning the ring" and "Pressing the centre" on the same page. So the only filled button is the one that finishes the page.
- **Done** is called **Keep changes**, or **Add to menu** for something new, also on the page for the name of a group.
- Below these buttons, the window says that the dial uses the changes as long as the window is open, and that **Save** makes them permanent.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: how a page for a function or a name is finished, and how its key is chosen.

## Impact

`settings/src/window.rs`, its tests, and docs/features.md. The file and odial itself stay as they are.
