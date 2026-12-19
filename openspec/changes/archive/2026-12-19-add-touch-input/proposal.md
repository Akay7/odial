# Proposal

## Why

The touchpad reports raw kernel events. The dial needs a clear "one finger went down, moved, lifted" and must not react to scrolling or pinching with several fingers.

## What Changes

- Turn kernel events into single-finger touches.
- Cancel a touch as soon as a second finger joins.

Different from the Python driver on purpose:

- Events are applied per frame, so X and Y always belong together.
- A finger that remains after a two-finger gesture does not start a new touch.
- A new touch at the same X or Y as the last one is recognised at once, although the kernel does not repeat unchanged values.

## Capabilities

### New Capabilities

- `touch-input`: which finger activity counts as a dial touch, and how lost events are handled.

### Modified Capabilities

## Impact

New `touch` module. No new dependencies.
