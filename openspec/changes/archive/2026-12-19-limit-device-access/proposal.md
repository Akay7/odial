# Proposal

## Why

The udev rules opened the touchpad, its light and `/dev/uinput` to every program the user runs. Any of them could then read touches or create a virtual keyboard. Only odial needs this access.

## What Changes

- The devices belong to a new system group, `odial`, that has no members.
- The installed program, `/usr/local/bin/odial`, belongs to root and gets that group when it starts (setgid). Being owned by root, it cannot be replaced by the user's other programs.
- odial opens the devices first and then gives the group up for good, before it reads its configuration, connects to the desktop or starts commands.
- An installed odial never logs touches and ignores `[layout]` for touchpads it knows, because any program can start it with its own configuration and read its log.
- Only the installing user can start the program.

Different from the Python driver on purpose: that one needs the whole user to be in the `input` and `uinput` groups.

Not covered: other packages may open `/dev/uinput` themselves. KDE Connect and Steam do. odial's rules do not take that away, because it would break them.

## Capabilities

### New Capabilities

### Modified Capabilities

- `installation`: who gets access to the devices.
- `daemon`: giving up the extra access.
- `configuration`: when a configured layout is used.

## Impact

New `privilege` and `log` modules; the start of `main`; `touchpad` and `output` take devices that are already open. Installing the program needs root and a reboot. `nix` features `process` and `user`.
