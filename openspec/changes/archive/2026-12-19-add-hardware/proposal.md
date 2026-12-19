# Proposal

## Why

The dial's decisions need real devices: the touchpad to read from, its light to show that the dial is on, and a virtual device to send keys and scrolling.

## What Changes

- Find the ASUS touchpad and follow its touches.
- Switch the DialPad light.
- Send key combinations and scrolling, and run commands.

Different from the Python driver on purpose:

- Only `hidraw` is used for the light. There is no I2C fallback, which needed access to the whole bus.
- A combination is released in reverse order, as on a real keyboard.
- Commands never block the dial.
- The virtual device offers only the keys the configuration uses.

## Capabilities

### New Capabilities

- `touchpad-access`: finding the touchpad and following it through lost events.
- `dial-light`: switching the light printed under the dial.
- `actions`: what sending keys, scrolling and running commands does.

### Modified Capabilities

## Impact

New `touchpad`, `light` and `output` modules. New dependencies: `tokio`, `nix` (one ioctl), `tracing`; `tempfile` for tests.
