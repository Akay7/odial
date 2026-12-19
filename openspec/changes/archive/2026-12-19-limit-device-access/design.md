# Design

## Why setgid

| Option | Why (not) |
|---|---|
| `uaccess` or a group for the user | Every program of the user gets access |
| System service with `SupplementaryGroups=` | The group stays with the process and with commands started from the dial. A system service also has to find the user's session by itself |
| Privileged helper that passes open devices | Any program could ask it for them, so it would have to recognise odial |
| **setgid program** | Only this file gets the group, it stays an ordinary user service, and the group is gone after the start |

## Order at the start

1. Read the arguments. Nothing is opened for `--check`.
2. Open the touchpad, the light and `/dev/uinput`. An error is kept for later, so that configuration problems are still reported first.
3. Set the real, effective and saved group to the user's own, so that the group cannot come back.
4. Make the process undumpable. Otherwise the user's other programs could take the open devices out of it with `ptrace` or `pidfd_getfd`.
5. Everything else.

The dynamic loader ignores `LD_PRELOAD` and similar variables for setgid programs, and removes some of them, such as `TMPDIR`, so commands from the dial do not see them. Device files are opened with close-on-exec.

After losing a device odial ends and systemd starts it again, so it never has to open a device later.

## What other programs can still do

They can start odial themselves or change its configuration, since both belong to the user. They can then learn how the dial is used and choose the keys that it sends while a finger uses it.

A configured layout could make the dial as large as the touchpad and reveal every touch. An installed odial therefore prefers the built-in layout when it knows the touchpad. For an unknown one the user has to add a udev rule first, and the layout is needed.

## Other accounts

A setgid program that everyone may run would give every local account the dial of whoever sits at the screen. The program file therefore has mode 2750 and an access list entry for the installing user.

## Why a reboot after the installation

udev changes the owner and mode of a device but keeps its access list. Entries from older rules or from `setfacl` would stay, and while there is a list, the mode does not reach the group's own entry, so odial would not get access either. A reboot creates the devices anew.
