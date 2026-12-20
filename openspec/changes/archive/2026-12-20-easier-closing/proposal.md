# Proposal

## Why

The dial is hard to get off the screen. It stays there for two minutes. If a program is highlighted, the centre starts it again and again instead of closing. If a program is the only function, the centre cannot close the dial without starting it.

ASUS describes for Windows that the picture disappears when the dial is not used for a while, and comes back at the next touch.

## What Changes

- The dial disappears from the screen when it has not been touched for 5 seconds. The light stays on. An open function stays open, so the next touch of the ring goes on turning. The new setting `hide_after` changes the time; 0 means never.
- A single function that only has a press action forms a menu, like several functions do. The centre opens and closes the dial, and runs the function only if it is highlighted.
- After a press action has run, nothing is highlighted any more, so the next press of the centre closes the dial.

Different from the Python driver on purpose: there the picture stays until the dial is switched off, and the centre never closes it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: hiding when unused, single press functions, and the highlight after a press action.
- `display-feed`: the display is told when the dial hides.
- `configuration`: the setting `hide_after`.

## Impact

`config`, `dial`, the default configuration and the README. Existing configurations stay valid. The messages to the display stay the same.
