# Proposal

## Why

The dial must only work while its user is at the screen. On Windows, odial asks whether the screen is locked. When the computer goes to sleep by itself and wakes up, Windows can show the lock picture with the clock, but still say that the screen is not locked. This was seen on the PX13 on 26 December. Then the dial works although only the clock is on the screen, so whoever touches it changes the volume or the brightness. The owner wants it to be off there, as after Win + L. This does not lock anything: Windows itself lets everybody past this picture for a while, see the design.

## What Changes

- On Windows, the dial also pauses while the lock picture is in front, whatever Windows says about the lock. It works again when the picture is gone.
- The log says "Windows shows the lock picture, so the dial pauses".

Different from the Python driver on purpose: that one does not look at the screen lock, and does not run on Windows.

## Capabilities

### New Capabilities

### Modified Capabilities

- `daemon`: who is at the screen on Windows.

## Impact

`src/windows/presence.rs` and `session.rs`, their tests, the README, docs/features.md and docs/windows-trials.md. The test of `odial-display` that looks at the real screen asks the same question, so it now skips itself at the lock picture instead of failing. Linux does not change.
