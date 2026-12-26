# Proposal

## Why

On Windows, odial cannot see the active window, keep the pointer still or tell who is at the screen yet. The dial of ASUS would react to every touch as well.

## What Changes

This follows `prepare-for-windows` and is the third of its seven changes. On Windows:

- the menu follows the active window.
- the pointer stands still and nothing is clicked while a finger is on the dial.
- the dial only works for whoever is at the computer's own screen, and pauses while that is locked.
- the driver of ASUS switches odial's dial and the light, so holding the icon and the idle timeout have no effect.
- odial pauses while `ASUSDialService` runs.

Limits that Windows sets, which the README names:

- The dial does not work in programs that run as administrator.
- While a finger is on the dial, other mice stand still too.
- A prompt for an administrator pauses the dial.

On Linux only the log changes: it also says at the start if someone else is at the screen. The Python driver only supports Linux.

## Capabilities

### New Capabilities

- `asus-dial`: living beside the dial of ASUS on Windows.

### Modified Capabilities

- `actions`: no administrator rights to reach programs of the administrator.
- `active-window`: the active window on Windows.
- `daemon`: who is at the screen on Windows.
- `dial-gestures`, `dial-light`: not while the driver of ASUS switches the dial.
- `pointer-hold`: holding the pointer on Windows.

## Impact

New files in `src/windows` and an example for the laptop. In shared code, `Presence` gives a reason, `Dial` can follow a switch, and the rule for the settings window moves from `kde` to `config`. README and docs/features.md.
