# Proposal

## Why

After the first six changes odial works on Windows, but only for somebody who builds it. This last one lets everybody install it, and keeps it from getting in the way of the dial of ASUS.

## What Changes

This follows `prepare-for-windows` and needs all changes before it.

- One setup file installs odial for all accounts, and updates it. It asks for an administrator once; the programs run without these rights.
- odial starts at sign-in. An administrator can switch that off for all accounts in the settings of Windows, and every user for their own account, with a switch in the settings window or `odial --autostart off`.
- The installer offers to switch off the dial of ASUS, because odial waits while that runs. Uninstalling brings it back.
- Every release also has the installer. If it cannot be built or fails its check, nothing is published, also not for Linux.
- README and the list for a release cover Windows.

The installer has no signature. Windows warns about it, and blocks it where Smart App Control is on. The README says so. The owner has decided this for the first release.

Nothing changes on Linux. The Python driver only supports Linux.

## Capabilities

### New Capabilities

### Modified Capabilities

- `asus-dial`, from `follow-windows-desktop`: switching the ASUS dial off, and bringing it back.
- `settings-window`: the switch for the start at sign-in.
- `installation`: the installer for Windows, uninstalling, the start at sign-in, and licences.
- `releases`: the installer belongs to a release.

## Impact

New in `packaging/windows`: the script for Inno Setup, and scripts to build and to check the installer. A job in `ci.yml`, and one more file in `release.yml`. `packaging/notices.py` and its texts, options of `odial`, a switch in `odial-settings`, version information and an icon in the programs, README, AGENTS.md and docs. Inno Setup is only needed to build.
