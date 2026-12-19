# Design

## Context

Stages 1 to 5 supply the parts. The daemon is one thread; see `AGENTS.md` for the design rules.

## Goals / Non-Goals

**Goals:** one place where the parts meet, small enough to read at once.

**Non-Goals:** reconnecting to devices inside the process; reloading the configuration.

## Decisions

- **One loop waits for touches, the dial's deadline, the window and the stop signal.** Its inputs and outputs are two small traits, so tests run it with a paused clock and no devices.
- **End with an error when a device is lost** and let systemd start odial again. That path is the same as a normal start, so it needs no code of its own.
- **Slow work is never awaited in the loop.** Holding the pointer and feeding the display are separate tasks behind channels; commands are only started.
- **Exit status 2 for what only the user can fix**, so that systemd does not retry: configuration, unknown touchpad, second instance.
- **Messages carry the complete state** instead of changes. That makes pacing, retries and a display that starts late work without further rules.
- **Keep the Python display's protocol and socket path** instead of inventing one before a native display exists.

## Risks / Trade-offs

- [`/tmp/dialpad.sock` could belong to another user of the machine] → It only receives function titles and values.
