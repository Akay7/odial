# Proposal

## Why

In the first trial on Windows, the volume and the brightness on the dial were about 0.3 seconds behind the finger and jumped. On Windows, starting a program for each number takes long, and the pauses that were meant for Linux came on top.

## What Changes

- odial reads the volume and the brightness on Windows itself when a value command is exactly `odial --value volume` or `odial --value brightness`. Such a value is on the screen at once, and follows for 0.2 seconds after the last step, because Windows needs a moment to act on it.
- While the brightness is turned, the dial shows what odial has set. Windows also tells older values in between, so the number jumped back.
- On both systems, the display gets a new picture up to about 80 times a second instead of 20.
- Commands of the user still run one at a time, 50 milliseconds after a step. While the dial turns, they start more often than before, because the pause between two pictures no longer comes on top.

The steps of the volume and the brightness on Windows have become finer, too. `read-windows-touchpad` describes them.

Different from the Python driver on purpose: it shows no values of its own on Windows, which it does not support.

## Capabilities

### New Capabilities

### Modified Capabilities

- `display-feed`: the pace, and values that need no program.

## Impact

`display`, and `output`, `value` and `brightness` of Windows.
