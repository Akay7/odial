# Design

## Context

`run` borrows one `Config` for its whole life. Parts of it are copied at the start: the settings and layout into `Dial`, `menu_slices` into the display feed, and the keys into the virtual device. The kernel fixes the keys of a virtual device when it is created, and odial can no longer open `/dev/uinput` then, because it has given up its group.

## Goals / Non-Goals

**Goals:** every section of the file takes effect on a reload, and the dial stays on.

**Non-Goals:** watching the file; starting a service that has ended because of an invalid file.

## Decisions

- **An explicit reload, not a watched file.** Editors save in different ways, the file may be a link, and an edit may be saved half-finished. The settings window can ask for the reload itself.
- **`SIGUSR1`, not `SIGHUP`.** A hang-up already stops odial cleanly, which is needed when a terminal with a running odial is closed. The services get `ExecReload=/bin/kill -USR1 $MAINPID`.
- **Load and check everything first, then replace.** This includes the layout for the touchpad. A failure leaves nothing half changed.
- **`operate` receives new configurations as one more event,** beside touches, windows and time. Signals and files stay in `main`, so the loop is tested without them.
- **`Dial` gets new settings and a new layout in place.** The profile goes through the existing `set_profile`, which already ignores an equal one. A changed layout ends the current touch, because its position no longer means the same.
- **The virtual device is replaced only if a key is missing.** Otherwise the desktop would see a device come and go on every reload. The new one is created where the first one is: only after the login manager has confirmed that the user is at the screen.
- **`/dev/uinput` stays open and is used again.** `evdev` 0.13.2 can only build a device on a file that it opens itself, so `output` sets up the device with its own few `ioctl` calls.
  - Alternative: a device with every key from the start. The desktop would then take it for a full keyboard, which can block the touchpad while "typing" and matters for the tablet mode of the PX13.
- **The settings window uses `systemctl --user try-reload-or-restart`.** It restarts a service whose file does not support reloading, and leaves a stopped one alone, as now.

## Risks / Trade-offs

- Creating a second device on the same open `/dev/uinput` after `UI_DEV_DESTROY` is not yet tried. → Task 1.1 checks this first. If it fails, the design is revised before anything else is built.
- The desktop needs a moment to notice a new device, so an action right after a reload with a new key can be lost. → The same happens after a restart today.
- `systemctl reload` reports success even if the file has a mistake. → The README keeps `odial --check` in front of it, and the log names the problem.
- After an update from 0.3.0 without a reboot or restart, the running programs do not know the signal, and the first reload ends them. → systemd starts the new version after 3 seconds. The README asks for a reboot or restart after an update.
- A signal in the first moment, before odial listens for it, ends the program. → systemd starts it again, and it reads the new file.
