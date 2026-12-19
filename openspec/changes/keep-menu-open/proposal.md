# Proposal

## Why

Pressing the centre in the menu without a highlighted function closed the dial. That happens easily when a press comes too early or the highlight is on the empty slice, and the user then has to start again.

## What Changes

- In the menu, the centre never closes the dial. Without a highlighted function it does nothing.
- A function that only has a press action runs, and the menu stays, so it can be run again.
- With a function open, or with a single function, the centre closes the dial as before.

An open menu goes away by opening a function and closing it, by switching the dial off, or after the idle time.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: what the centre does in the menu.

## Impact

`Dial::press` and the README.
