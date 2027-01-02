# Proposal

## Why

On Windows, everything that needs a finger on the touchpad is tried by hand, from a list of 45 points that are still open. That takes long, disturbs the work at the laptop, and has to be repeated for each release. On Linux, a simulated touchpad does this already.

## What Changes

- GitHub builds a virtual touchpad for Windows that odial finds like the one of the ProArt PX13, installs it on its own computer, and uses odial with it.
- The first checks are for touches (the pointer, taps, a press, another mouse, a killed odial) and for the menu of the program in front.
- At first they only report. They are not part of the checks that a release waits for.
- If one fails, its log and a picture of the screen can be downloaded.

The virtual touchpad is never installed on anybody's own computer, because it makes Windows trust a new certificate. How the dial feels, lock and sleep, a second screen, the driver of ASUS and real games stay with a person.

Nothing changes for users of odial. The Python driver has no such tests.

## Capabilities

### New Capabilities

### Modified Capabilities

- `system-tests`: what is tried on Windows, and where.

## Impact

A new folder `tests/windows-touchpad` with a small driver in C, a workflow of its own, AGENTS.md and docs/windows-trials.md. No change to the programs here; what the tests have found is in `notice-missed-windows`.
