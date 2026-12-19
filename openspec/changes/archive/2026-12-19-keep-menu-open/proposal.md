# Proposal

## Why

Pressing the centre with a function open closed the whole dial, so using another function meant opening it again. The owner expects to go back one step at a time: from the function to the menu, and from the menu out.

## What Changes

- With a function open, the centre goes back to the menu, with nothing highlighted.
- In the menu, the centre opens the highlighted function. With nothing highlighted it closes the dial, so pressing twice leaves a function and then the dial. The light stays on.
- A function that only has a press action runs, and the menu stays as it is.
- A single function has no menu to go back to, so the centre closes the dial as before.

Different from the Python driver on purpose: there, the picture stays as long as the light is on.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: what the centre does in the menu and in a function.

## Impact

`Dial::press`, the README and the comments in the default configuration.
