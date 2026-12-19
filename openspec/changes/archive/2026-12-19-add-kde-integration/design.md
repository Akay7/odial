# Design

## Context

Plasma 6 has no D-Bus call for the active window, but KWin scripts can see it and call D-Bus. KWin offers `enabled` for each input device and saves it in `kcminputrc`.

## Goals / Non-Goals

**Goals:** no failure leaves the user without a touchpad.

**Non-Goals:** Plasma 5, X11, other desktops.

## Decisions

- **A KWin script reports to odial**, the approach already proven in the Python driver. Alternative: the `wlr-foreign-toplevel` protocol, which KWin does not offer.
- **A marker file in `$XDG_STATE_HOME/odial`**, not in the runtime directory, because KWin's saved setting survives a reboot and so must the marker. It is written before the touchpad is switched off.
- **A `watch` channel carries the wanted state** to one task. A slow KWin never blocks the dial, and quick taps collapse into nothing.
- **The bus name doubles as a single-instance lock.** A second odial would send every action twice.
- **Tests talk to a fake KWin over a direct connection**, so they need no session bus and cannot touch the desktop.

- **Scripts are started with `Scripting.start`**, not through the script's own object. KWin reuses script ids after an unload, so that object can belong to another script.

## Risks / Trade-offs

- [The user toggles the touchpad in the middle of a dial touch] → odial switches it on at the end of the touch. Rare, and visible at once.
- [Every dial touch makes KWin save its settings] → Same as the Python driver.
