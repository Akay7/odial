# Proposal

## Why

The owner has tried the dial on the PX13 with Windows, where the touchpad driver of ASUS switches it, and wants both systems to work the same: with the swipe alone. When the dial was switched on, nothing on the screen showed it until the next touch, so it seemed to need half a minute.

## What Changes

- Only the swipe from the corner icon switches the dial. Holding a finger on the icon does nothing any more.
- The swipe that switches the dial on also brings it to the screen. It leaves again after `hide_after`, as always. If the dial is already on when odial starts or the screen is unlocked, it stays away.
- By default, the dial no longer switches off after two minutes without a touch. `idle_timeout` can still be set.
- The settings `activation_time` and `swipe` have no effect any more. Files with them stay valid, and `swipe = false` is named in the log and in the settings window.

Different from the Python driver on purpose: there, holding the icon switches the dial, and so does time.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: no holding, and the swipe opens the dial.
- `daemon`: what happens as time passes.
- `configuration`: the default of `idle_timeout`, and two settings without effect.
- `display-feed`: when switching on shows something.
- `asus-dial`: a swipe that the driver of ASUS acts on opens the dial, too.

## Impact

`dial`, `config` and `daemon`, both default configurations, the README and the system tests.
