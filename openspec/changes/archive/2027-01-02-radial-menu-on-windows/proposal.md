# Proposal

## Why

The ring can point in the radial menus of apps and games, but only on KDE Plasma. On Windows, where most games are played, a function with `wheel` does nothing yet.

## What Changes

- On Windows, a finger on the ring holds the key or mouse button of the wheel and points, and lifting picks the entry, as on KDE Plasma.
- The cursor goes around the middle of the active window, also on a second screen and with a scaled desktop.
- The mouse moves without the acceleration of Windows. No setting of Windows is changed for it.
- Buttons and sticks of a controller work if the free driver ViGEmBus is installed. Windows itself has no way to add a controller that games see. odial neither brings nor installs the driver. Without it, such a function does nothing, and the log says why.
- The button is released in every case. If Windows refuses that for a moment, odial does it as soon as it can. If odial ends before, it does so when it has started again.
- On both systems, the radial menu also closes when another program with the same functions comes to the front. So far, the button stayed down then.
- The settings window offers the radial menu on Windows too, and says what needs the driver.

Different from the Python driver on purpose: it has no radial menus, and no Windows.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `radial-menu`: holding, pointing, the controller and letting go on Windows.
- `active-window`: the place of the window on Windows.
- `settings-window`: setting up a radial menu on Windows.

## Impact

`src/wheel.rs` (new, what both systems share), `src/linux/wheel.rs`, `src/windows/{wheel,gamepad,keys,output}.rs`, `src/{dial,daemon,config}.rs`, `settings/src/window.rs`, `settings/src/{linux,windows}/words.rs`, `config/default-windows.toml`, the README and docs/features.md. No new crates, rights or settings.
