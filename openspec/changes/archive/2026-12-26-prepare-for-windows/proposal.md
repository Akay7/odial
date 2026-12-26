# Proposal

## Why

odial shall also run on Windows, on the same ProArt PX13. All three programs assume Linux everywhere, and it is not known yet whether the touchpad can be used beside the driver of ASUS. Both have to be settled before anything is built on it.

## What Changes

This is the first of seven changes that together make the Windows version:

| | Change | Needs |
|---|---|---|
| 1 | `prepare-for-windows` | |
| 2 | `read-windows-touchpad`: touches, light, keys | 1 |
| 3 | `follow-windows-desktop`: active window, pointer, who is at the screen, the dial of ASUS | 1 |
| 4 | `connect-windows-programs`: pipes, reload, stop, log, restart | 1 |
| 5 | `show-dial-on-windows` | 4 |
| 6 | `open-settings-on-windows` | 3, 4, 5 |
| 7 | `install-on-windows` | all |

This one:

- tries the risky parts on the laptop with a small example, and writes down what it finds.
- separates what belongs to Linux from what both systems share. Nothing changes for users.
- makes the three programs compile on Windows, where `odial --check` already works. The job on GitHub that checks this comes with `install-on-windows`.

The Python driver only supports Linux.

## Capabilities

### New Capabilities

### Modified Capabilities

None: the behaviour on Linux stays as it is, and there is nothing to use on Windows yet.

## Impact

The module structure of all three crates, their dependencies and tests, `.gitattributes` and AGENTS.md.
