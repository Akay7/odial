# Proposal

## Why

On Windows, a click on the dial on the screen opens its settings. The owner wants the same: the dial is where one notices that its menu should be different.

## What Changes

- A left click on the dial on the screen opens the settings window.
- Breaking: the dial takes mouse clicks now. Beside its circle they still reach what is below.

The display and the settings stay two programs. The display always runs and stays small; the settings only run while their window is open.

Different from the Python driver on purpose: there, a double click makes the dial movable, and there are no settings.

## Capabilities

### New Capabilities

### Modified Capabilities

- `on-screen-dial`: clicks.
- `installation`: the settings window must survive a restart of the display.

## Impact

`display/src/overlay.rs` and `dist/odial-display.service`. No new dependencies.
