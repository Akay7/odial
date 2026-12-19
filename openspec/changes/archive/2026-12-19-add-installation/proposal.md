# Proposal

## Why

Access to the devices is granted by hand today and is gone after a reboot, and the driver must be started in a terminal.

## What Changes

- udev rules that give the logged-in user access to the devices odial needs, and to no others.
- A systemd user service that starts odial with the desktop.
- A README with installation, use, configuration and removal.

Different from the Python driver on purpose:

- No installer script, no new user groups and no access to the whole I2C bus or to all input devices.

## Capabilities

### New Capabilities

- `installation`: device access and starting with the desktop.

### Modified Capabilities

## Impact

New files in `dist/` and a README. The touchpads' ids are listed in both `src/config.rs` and the udev rules; a test compares them.
