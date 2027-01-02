# Proposal

## Why

Since `take-dial-from-windows`, odial keeps the dial that the touchpad driver of ASUS reports to Windows. So the dial of Windows cannot be used while odial runs, also not in an app that has tools of its own for the Surface Dial, such as some drawing programs. The owner wants it in chosen apps.

## What Changes

- A new setting for an application: `windows_dial = true`. While that app is active, odial leaves the dial to Windows: it does nothing with touches, its dial is not on the screen, and Windows scrolls, shows its round menu or lets the app react. In every other app, odial's dial works as before.
- The page of an app in the settings has a switch for it, **Use the Windows dial in this app**, only on Windows. It is off by default. While it is on, the page does not show the functions, which stay in the file, and none are needed.
- The light stays on and the pointer still during a touch.
- The setting does nothing on Linux, and on Windows without the touchpad driver of ASUS, because Windows has no such dial then. odial's dial works there with the functions of the app.
- There, holding the centre opens the menu of Windows and not odial's settings. Those are in the Start menu.

Different from the Python driver on purpose: that one is only for Linux, where the desktop has no dial of its own.

## Capabilities

### Modified Capabilities

- `asus-dial`: when odial leaves the dial to Windows.
- `configuration`: the new setting.
- `dial-gestures`: what touches do meanwhile.
- `settings-window`: the switch.

## Impact

`src/config.rs`, `src/dial.rs`, `src/main.rs`, the settings window, the texts and the examples. No new crates or rights.
