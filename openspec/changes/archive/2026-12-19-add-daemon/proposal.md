# Proposal

## Why

The parts exist but nothing runs them together. Users need one command, and the on-screen dial needs to know what to show.

## What Changes

- Add the `odial` command, which runs the dial until it is stopped, and can check a configuration.
- Feed the Python project's on-screen dial (`dialpad_ui.py`) through its existing socket.

Different from the Python driver on purpose:

- The dial works without its light, without KDE and without the on-screen dial; each is reported once.
- Stopping, or losing a device, always releases the pointer and darkens the light.
- A second instance refuses to start.
- The display gets complete pictures at the pace it can read, and no rotation progress.

## Capabilities

### New Capabilities

- `daemon`: starting, running and stopping odial, and its command line.
- `display-feed`: what an on-screen dial is told.

### Modified Capabilities

## Impact

New `daemon` and `display` modules and the `odial` binary. New dependencies: `anyhow`, `clap`, `serde_json`.
