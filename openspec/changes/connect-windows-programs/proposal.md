# Proposal

## Why

On Linux, D-Bus, sockets, signals and systemd connect the three programs, restart them and keep their log. Windows has none of these. Without a replacement the display learns nothing, the settings window has no preview, and nothing starts odial again.

## What Changes

This is the fourth of the seven changes for Windows. It follows `prepare-for-windows`, which has the order of all stages. It can be made at the same time as stages 2 and 3; stages 5 and 6 build on its messages.

On Windows:

- The programs talk over named pipes that only their own user can open.
- `odial --reload` applies an edited file, and `odial --stop` ends odial and its display.
- `odial --session` runs both and starts them again after a failure, by the rules of the systemd services.
- Signing out, shutting down or closing the terminal switches the dial off first.
- The log goes to files with a limited size.
- All programs print to the terminal that they are started from, and open none of their own.

`odial-display` receives everything but draws nothing yet. The settings window does not use its end yet, and starting at sign-in comes with the installer.

On Linux, one detail changes: a request to reload also counts if it comes while odial reads its file. The Python driver only supports Linux.

## Capabilities

### New Capabilities

### Modified Capabilities

- `daemon`: commands to a running odial, stopping, the log, and running both programs.
- `display-feed`: the messages also go over a pipe, and only to programs of the same user.
- `on-screen-dial`: receiving them there.

## Impact

`log` and `main` in `odial`, the rules for starting again, new modules for Windows in `odial` and `odial-display`, a build script and a manifest for all three programs, `tokio` and `windows` as dependencies for Windows, AGENTS.md. No new dependency on Linux.
