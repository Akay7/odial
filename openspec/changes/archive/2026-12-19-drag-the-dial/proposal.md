# Proposal

## Why

The dial on the screen can cover what the user works on. The owner wants to push it aside with the mouse, as was possible with `dialpad_ui.py`.

## What Changes

- The dial can be dragged with the left mouse button and stays where it was put, also after it was closed and after a restart.
- A press that does not move is still a click and opens the settings, now when the button is released.
- The dial disappears from the screen when a click opens the settings, because it would lie on top of their window. It comes back when it is used again.

The `[display]` section places the dial until it is dragged for the first time.

## Capabilities

### New Capabilities

### Modified Capabilities

- `on-screen-dial`: dragging.

## Impact

`display/`: new modules `drag` and `place`. The place is kept in `~/.local/state/odial/display-place`.
