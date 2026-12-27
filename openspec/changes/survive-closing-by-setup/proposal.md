# Proposal

## Why

When the owner ran Setup while the settings window was open, the window did not close, although nothing in it was unsaved. After "Cancel" in Setup it looked stuck: the switch for the start did not move, although it had done its work, and the cross did nothing. Only ending the program helped.

Setup uses `taskkill`, which asks every window of a program to close. One of them is hidden and belongs to the library `winit`: it passes on what other threads have to say, such as the result of saving, and also that the window shall close. It obeys, and from then on the window hears nothing of that. Mostly the window has closed before, so this was not seen earlier.

## What Changes

- The hidden window ignores such a request from the start, also while the visible one is still opening, like all hidden windows of odial itself do already. The visible one closes or asks, as after a click on its cross.
- If the user keeps the window open then, it goes on working.

Setup stays as it is: anybody can use `taskkill`, and so can other tools.

The request also reaches windows of the input method, for writing Chinese, for example. On the PX13 they were still there afterwards, on another desktop they were not. As this concerns every program that is asked like that, nothing is done about it.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: what happens when another program asks it to close.

## Impact

A new module `settings/src/windows/closing.rs`, `settings/src/main.rs`, `window.rs` of both systems, a test that runs the program on a desktop of its own, and the design of `install-on-windows`. On Linux nothing changes: a window there has no hidden ones that could be asked.
