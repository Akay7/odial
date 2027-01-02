# Proposal

## Why

On Windows, a radial menu with a button or a stick of a controller needs the driver ViGEmBus. Its author ended the project in 2023, it has to be installed by an administrator, and it stays when odial goes. The owner wants odial to depend on as little as possible on Windows, and does not want this driver at all. Every other way to add a controller that games see needs a driver too.

## What Changes

- On Windows, odial has no controller any more and does not look for a driver.
- A wheel with a button or a stick of a controller does nothing there, as before without the driver, and the log names it once with the reason. The file stays valid, so one file fits both systems.
- The settings window on Windows offers neither these buttons nor the sticks. If a wheel from the file has one, it is shown and kept, and the window says that it only works on Linux.
- Linux stays as it is: the kernel has virtual controllers itself.

Nobody loses anything, because no version with radial menus on Windows was published yet. Keys, the buttons of the mouse, the cursor and the mouse work on Windows without any driver.

The Python driver has no radial menus, so nothing differs from it here.

## Capabilities

### Modified Capabilities

- `radial-menu`: the virtual gamepad is only for KDE Plasma.
- `settings-window`: what the page for a wheel offers on Windows.

## Impact

`src/windows/gamepad.rs` and its tests go, with what `src/windows/wheel.rs` and `src/windows/output.rs` have for it (`src/config.rs` lets them ask), and two features of the crate `windows`. Also the settings window, README.md, config/default-windows.toml, docs/features.md and docs/windows-trials.md.
