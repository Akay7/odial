# Proposal

## Why

This is the dial itself: deciding from touches when it switches on, which function is picked and when a rotation step happens.

## What Changes

- Hold the corner icon to switch the dial on or off; switch it off when idle.
- Rotate on the ring, pick from a menu and press the centre.
- Keep the pointer still while a finger uses the dial.

Different from the Python driver on purpose:

- The icon works by time alone, so a perfectly still finger switches the dial on schedule.
- Only touches that start on the dial use it. Moving the pointer across the dial does nothing.
- Rotation goes on when the finger drifts outside the ring, and leftover degrees count towards the next step.
- A press needs a touch that starts on the centre button, so sliding over it does not press it.
- Activity means single-finger touches, not every touchpad event.

## Capabilities

### New Capabilities

- `dial-gestures`: switching the dial, rotation, the function menu, centre presses and holding the pointer.

### Modified Capabilities

## Impact

New `dial` module, built on `config` and `touch`. No new dependencies.
