# Proposal

## Why

odial reads its configuration only when it starts. To apply a change, both services are restarted, also by the settings window. A restart switches the dial off, so the user has to swipe again to try what they have just changed. If the edited file has a mistake, odial does not come back at all until it is corrected.

## What Changes

- `systemctl --user reload odial odial-display` makes both programs read their configuration again while they keep running. The dial stays on.
- The new functions take effect like those of another window: a changed menu starts at its beginning, an unchanged one is not interrupted.
- If the new configuration cannot be used, the old one stays in use and the log names the problem.
- The settings window reloads instead of restarting.

The file is not watched: a change applies when the user asks for it, so a half-finished edit does nothing.

Different from the Python driver on purpose: a mistake in the file does not end a running odial, and the dial stays on when the configuration changes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `daemon`: reading the configuration again.
- `on-screen-dial`: using a new position without a restart.
- `settings-window`: saving leaves the dial on.
- `installation`: the services can be reloaded.

## Impact

`main`, `daemon`, `dial`, `display`, `output`, the main loop of `odial-display`, `apply` in `odial-settings`, both service files and the README. The configuration format and the messages to the display stay the same.
