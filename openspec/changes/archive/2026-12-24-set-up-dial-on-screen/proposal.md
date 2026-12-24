# Proposal

## Why

How long the dial stays on the screen can only be changed in the configuration file, and it cannot be switched off there at all: that takes stopping a service. The owner wants to choose both in the settings window.

## What Changes

- The settings window gets a page for the dial on the screen, with a tab of its own beside the one for the apps.
- On it the user chooses after how many seconds an unused dial leaves the screen, or that it stays. This is the existing setting `hide_after`.
- On it the user also switches the dial on the screen off and on. The touchpad, its light and all functions keep working without the picture. The new setting is `show` in the section `[display]`, which is on by default.
- Changes on this page are saved and used at once, without the button **Save**, so that the user sees them on the dial beside the window. Menus still have to be saved, because a half-finished one is of no use.

Choosing between styles of the dial follows as a change of its own, on the same page.

Different from the Python driver on purpose: it has no settings window, and its picture is switched off by not starting it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `configuration`: the setting `show`.
- `on-screen-dial`: no picture while it is switched off.
- `settings-window`: the page for the dial on the screen.

## Impact

`config`, `overlay` and `reload` in `odial-display`, `document` and `window` in `odial-settings`, the default configuration, the README and the system tests. Existing configurations stay valid. Versions before this one refuse a file that contains `show`.
