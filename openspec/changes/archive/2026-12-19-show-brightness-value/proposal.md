# Proposal

## Why

With the default configuration, the dial shows the volume in percent but nothing for the brightness, because that function has no value command.

## What Changes

- The default Brightness function shows the brightness of the built-in screen in percent.
- The command reads `/sys/class/backlight`, which every account may read. The Python project needs `brightnessctl` for this.
- It waits 0.1 seconds first: on a ProArt PX13, the file followed a change after up to 80 milliseconds, later than odial reads values.

Users with their own `[[default.function]]` entries have to add the two lines themselves.

## Capabilities

### New Capabilities

### Modified Capabilities

- `configuration`: what the built-in functions show.

## Impact

Only `config/default.toml`.
