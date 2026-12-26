# Proposal

## Why

On Windows, nothing shows yet what the dial is doing. The dial on the screen shall appear there as on Linux, and look like a part of Windows 11.

## What Changes

This is stage 5 of the seven in `prepare-for-windows`. It follows `connect-windows-programs`, which brings the messages, reload and stop to the display.

- The dial appears above other windows on the screen of the active window, takes no focus, and can be dragged. It is sharp at every scale, such as 150 %.
- A new style, **Windows colours**, follows the light or dark mode and the accent colour of Windows, and uses its font. It is the default there. `kde` and `windows` are two names for the colours of the desktop, so a file works on both systems. Classic, Dusk, Light and Minimal are the same as on Linux.
- Breeze icons do not exist on Windows. The display brings its own set instead: Fluent UI System Icons, under the MIT licence.

A click on the dial does nothing yet; `open-settings-on-windows` adds that.

On Linux nothing changes, except that `style = "windows"` is accepted and means the colours of KDE.

The Python driver only supports Linux.

## Capabilities

### New Capabilities

### Modified Capabilities

- `on-screen-dial`: the style, the scale and the screen on Windows.
- `configuration`: the style `windows` and its default, icons by name, one file for both systems.

## Impact

`display/`: the scale in `picture`, and a window, fonts and icons for Windows. `config` and `scheme` in `odial`. The icon names in `config/default-windows.toml` and in the ready-made functions of `odial-settings`. New folder `display/icons` with its licence. Windows API features for the crate `windows`. README and docs/features.md.
