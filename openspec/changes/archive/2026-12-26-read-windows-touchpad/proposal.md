# Proposal

## Why

`prepare-for-windows` lets odial compile on Windows, but there it has no touchpad and no keys. This stage follows it and gives odial its hands: it reads the dial on the PX13, switches its light and carries out the actions. The other stages build on that.

## What Changes

On Windows 11, for an ordinary user and without a driver of its own:

- odial finds the ASUS touchpad and follows one finger by the same rules as on Linux.
- The light goes on and off.
- Keys, mouse buttons, scrolling and commands do the same as on Linux. Commands run with `cmd`.
- The brightness keys change the brightness directly, because Windows has no such keys for programs.
- `odial --value volume` and `odial --value brightness` print the value in percent. A second default configuration, `config/default-windows.toml`, uses them.

Different on Windows, because of its limits:

- Other programs can read the touchpad too, so a configured `[layout]` always comes first.
- The dial does not work while the touchpad is switched off in Windows.

Not yet: odial itself only acts from `follow-windows-desktop` on, which finds out who is at the screen. Until then an example shows the dial at work.

Nothing changes on Linux. The Python driver only supports Linux.

## Capabilities

### New Capabilities

### Modified Capabilities

- `touchpad-access`: finding and following the touchpad on Windows.
- `actions`: keys, brightness and commands on Windows.
- `configuration`: the values of Volume and Brightness on Windows.

## Impact

The Windows parts `devices` and `output`, `touch`, the new `contacts`, the choice of the default configuration in `config`, the option `--value` in `main`, and more features of the crate `windows`. New: `config/default-windows.toml`, the example `windows_dial`, and the description of the touchpad for the tests.
