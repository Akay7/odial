# Proposal

## Why

Switching the dial on also put it on the screen, although the user may not want to use it yet. The owner wants the gesture to only make the dial ready. The picture should come when the dial is used, and go when it is no longer needed.

## What Changes

- Switching on only lights the dial on the touchpad.
- The dial opens on the screen when the centre is pressed or a finger touches the ring.
- Pressing the centre opens the highlighted function, as before. Pressing it again closes the dial on the screen instead of going back to the menu. The light stays on.
- Pressing the centre without a highlighted function closes the dial too. A function that only has a press action runs, and the dial closes.

Different from the Python driver on purpose: there the picture appears with the light, and the centre goes back to the menu.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: when the dial opens and closes, and what the centre does.
- `display-feed`: the display hides while the dial is closed.

## Impact

`dial` and `display`. The messages to the display stay the same.
