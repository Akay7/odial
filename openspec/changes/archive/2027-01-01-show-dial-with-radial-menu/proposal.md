# Proposal

## Why

For every function, the user can choose for an app whether the dial is on the screen. Only a radial menu ignored that: a touch of the ring always took the dial away. So the switch "Show the dial on the screen for this app" was on, and nothing was shown.

## What Changes

- With a function for a radial menu, the dial is on the screen or not as with every other function: a touch of the ring brings it there, and the existing switch for the app, or the one for all apps, keeps it away.
- There is no new setting.

Different from the Python driver on purpose: it has no radial menus.

## Capabilities

### Modified Capabilities

- `radial-menu`: the dial on the screen while the ring points.

## Impact

`src/dial.rs`, `tests/dial.rs`, the README, docs/features.md, and the tests in the virtual machine.
