# Features

Each stage is one OpenSpec change: spec, failing tests, implementation, independent review, archive.

## First version: ProArt PX13 on KDE Plasma (Wayland)

| Stage | Feature | What it gives the user | Status |
|---|---|---|---|
| 1 | Configuration | One TOML file for settings, touchpad layout and per-app functions, with built-in defaults | done |
| 2 | Touch input | Reliable single-finger tracking; two-finger scrolling never triggers the dial | done |
| 3 | Dial gestures | Corner hold turns the dial on and off (until 43), ring rotation, function menu, centre press, switch-off when idle | done |
| 4 | Hardware | Finds the touchpad, switches the DialPad light, sends keys and scrolling | done |
| 5 | KDE integration | Functions follow the active window; the pointer stays still while the dial is used | done |
| 6 | Daemon | The `odial` command that ties it together, and the feed for the on-screen dial | done |
| 7 | Installation | systemd user service and udev rules, so device access survives a reboot | done |
| 8 | Device access | Only odial can open the devices, not every program of the user | done |
| 9 | Several accounts | Every account can use the dial with its own configuration, and only whoever is at the screen controls it | done |
| 10 | On-screen dial | `odial-display` shows the menu and values as an overlay, for every account, without Python | done |
| 11 | Corner swipe | A swipe from the corner icon to the centre switches the dial, as on Windows | done |
| 12 | Opening on touch | Switching on only lights the dial; it appears on the screen when touched, hides when not used, and the centre goes back one step at a time | done |
| 13 | Settings window | `odial-settings` sets up the dial menu of each app, without editing a file | done |
| 14 | Settings from the dial | A click on the dial on the screen opens the settings, as on Windows | done |
| 15 | Lighter display | The dial on the screen uses about 6 MB instead of 36 | done |
| 16 | Dragging the dial | The dial on the screen can be dragged with the mouse and stays there | done |
| 17 | Packages and releases | A version tag publishes the programs on GitHub and a package for openSUSE Tumbleweed | done |
| 18 | Layouts for common programs | Adding a known program, such as Firefox, GIMP or Blender, in the settings window fills its menu with fitting functions | done |
| 19 | Groups | A function of the menu can be a group with functions of its own, such as "Programs", as on Windows | done |
| 20 | Reloading the configuration | A changed configuration applies while the dial stays on, and a mistake in it does not stop odial | done |
| 21 | Dial beside the settings | The dial stays on the screen while the settings window is open, with the menu of the app used before | done |
| 22 | System tests | The installed odial is tried in a virtual machine, on any computer and on GitHub | done |
| 23 | Settings of the dial on the screen | The settings window says when an unused dial leaves the screen, or that it stays, and switches the picture off | done |
| 24 | Styles | The dial on the screen has five looks to choose from, such as Dusk or the colours of KDE, and two sizes | done |
| 25 | Preview of menus | The settings window opens on the app used last, and the dial shows the app chosen there and its changes before they are saved | done |
| 26 | Raising the settings | A click on the dial brings back a settings window that is minimised or behind others, with the menu for the current app | done |
| 27 | Showing what is not saved | The settings window marks the menus and functions that are not saved, and names them beside Save | done |
| 28 | Adding several apps | The search for apps stays open and as it was, marks the apps that were added, and can be limited to those with a ready-made menu | done |
| 29 | Asking like KDE | Closing with unsaved changes opens a dialog with Save, Discard and Cancel, and buttons have the colours of KDE | done |
| 30 | No picture for an app | The dial can stay off the screen for a single app, such as a game that shows itself what is chosen, and works as before | done |
| 31 | Adding the app in use | The settings window offers to add the app that was used last if it has no menu, such as a game that is not in the search | done |
| 32 | Holding the centre | Holding the centre of the dial for a second opens the settings, also in a game that has the mouse, and the dial stays above full-screen windows | done |
| 33 | Asking to add an app | The settings window asks in a dialog whether to add the app that was used last if it has no menu, with its name filled in | done |
| 34 | Files of other versions | A setting that odial does not know is skipped and named instead of stopping it, so that going back to an earlier version works | done |
| 35 | Minimised settings | The dial leaves the screen as usual while the settings window is minimised, and stays while it is shown | done |
| 43 | Switching by the swipe alone (`switch-by-swipe`) | Only the swipe switches the dial, on both systems, and it brings the dial to the screen at once. Holding the icon and the switch-off after two minutes are gone; `idle_timeout` can bring the latter back | done |
| 44 | Values at once (`show-values-at-once`) | The number for the volume and the brightness follows the finger on Windows, and the picture changes faster on both systems | done |
| 45 | Menu for Edge (`menu-for-edge`) | Microsoft Edge has the ready-made menu of Chrome and Chromium, on both systems | done |
| 46 | Holding the centre on Windows (`settings-by-holding-on-windows`) | Holding the centre brings the settings to the front also on Windows, the dial leaves the screen while they are minimised, and the app in use can be added | done |
| 47 | Turning with a key held (`add-modifier-keys`) | A function can have the key Shift, Ctrl or Alt: hold it and turn, for example for the volume, whatever the dial shows. Both systems tell whether one is held, without access to the keyboard | done |
| 48 | Explaining the keys (`explain-modifier-keys`) | The centre of the dial names the keys that can be held for functions, and the settings window says what a key does | done |
| 49 | Pausing at the lock picture (`pause-at-lock-picture`) | On Windows, the dial also does nothing while the lock picture is shown after sleeping, even if Windows does not count that as locked | done |
| 50 | Clearer page for a function (`clearer-function-page`) | In the settings, the keys of a function are round choices, and the button that ends the page says what it does, with a sentence about when the dial uses the changes | done |
| 51 | Reset to default (`reset-to-default`) | In the settings, a ready-made menu or function can be brought back as odial came with it | done |
| 52 | Telling when the start is off (`tell-when-start-is-off`) | On Windows, the settings say so if odial does not start at sign-in, because the user or an administrator has switched that off | done |
| 53 | One name for the settings (`rename-settings-window`) | The settings window is called "odial settings" in the program menu, in the Start menu and in Setup, as in its title bar, and no longer "Dial settings" | done |
| 54 | Closing by Setup (`survive-closing-by-setup`) | On Windows, the settings window does not hang any more if Setup asks it to close and the user keeps it open | done |
| 55 | Staying behind (`keep-chosen-window`) | On Windows, a settings window that has just opened does not come back in front of another window that the user has chosen meanwhile | done |
| 56 | Media keys with a key held (`media-keys-while-held`) | On KDE Plasma, functions for the volume, the brightness and the media player also work with Ctrl and Alt, and not only with Shift | done |
| 57 | Radial menus (`radial-menu`) | On KDE Plasma, the ring can be for a radial menu of an app or game, such as a weapon wheel: a touch holds its button, and the finger points with the cursor, the mouse or a stick of a virtual gamepad. The settings window sets it up | done |
| 58 | Dial with radial menus (`show-dial-with-radial-menu`) | While the ring points in a radial menu, the dial is on the screen like with every other function, unless it is switched off for the app or for all | done |
| 59 | Dial for each function (`show-dial-per-function`) | A function can keep the dial off the screen while it is used, and the menu of the app is still shown. The page for the function has a switch for it | done |
| 60 | Radial menus on Windows (`radial-menu-on-windows`) | The ring can also be for a radial menu on Windows, with keys, the buttons of the mouse, the cursor and the mouse | done |
| 61 | Dial of Windows (`take-dial-from-windows`) | On Windows, turning the dial no longer scrolls the window under the pointer as well, and holding the centre no longer opens the round menu of Windows | done |
| 62 | No driver for controllers (`drop-controller-on-windows`) | Radial menus with a button or a stick of a controller only work on Linux, where the kernel has virtual controllers itself. On Windows, odial uses no driver of somebody else for that, and the settings window does not offer them | done |
| 63 | Dial of Windows in an app (`windows-dial-in-apps`) | On Windows, chosen apps can have the dial of Windows: turning scrolls, holding the centre opens its round menu, and odial does nothing there | done |
| 64 | Names of apps (`name-apps`) | An app can be renamed in the settings, and a new one is called "Blender" instead of "(Unsaved) — Blender 5.3.1". The title of a menu is only the name, and what it is for stands below it | done |
| 65 | View menu of Blender (`blender-radial-menu`) | The ready-made menu for Blender has View: the ring points in Blender's own round menu with the sides, the camera and what is selected. On Windows, this also works at the edge of its window | done |
| 66 | Window in front (`notice-missed-windows`) | On Windows, the dial also has the menu of the right app if Windows does not tell that a window has come to the front, as happens with folders and the taskbar | done |

## Windows 11 on the ProArt PX13

Each stage is a change in `openspec/changes`, or in its folder `archive` once it is done. "Done" means built, tested and reviewed. What nobody has tried by hand yet is in [windows-trials.md](windows-trials.md).

| Stage | Feature | What it gives the user | Needs | Status |
|---|---|---|---|---|
| 36 | Preparing (`prepare-for-windows`) | Nothing by itself: the programs compile on Windows, and `odial --check` works | | done |
| 37 | Touchpad (`read-windows-touchpad`) | Touches, the light, keys, scrolling and commands, and `odial --value` for volume and brightness. `odial` itself uses them from the next stage on, which knows who is at the screen | 36 | done |
| 38 | Desktop (`follow-windows-desktop`) | Functions follow the active window, the pointer stays still, and only whoever is at the screen controls the dial, beside the driver of ASUS | 36 | done |
| 39 | Programs (`connect-windows-programs`) | `odial --session` runs odial and its display and starts them again after a failure, `odial --reload` and `odial --stop` reach them, and the log is in files. The display gets everything, and draws it from the next stage on | 36 | done |
| 40 | On-screen dial (`show-dial-on-windows`) | The dial on the screen, by default in the colours and with the font of Windows, sharp on every screen, and with icons for the built-in and ready-made functions | 39 | done |
| 41 | Settings window (`open-settings-on-windows`) | The settings with the look of Windows 11 and the programs of the Start menu. They open with `odial-settings` or a click on the dial | 38, 39, 40 | done |
| 42 | Installer (`install-on-windows`) | One setup file, starting at sign-in, a switch for that in the settings window, and switching off the dial of ASUS | all | done |

## Later

- Required co-activator key for the corner icon
- X11, GNOME, Sway, Hyprland and Niri
- Checked layouts for other ASUS models, and I2C access where `hidraw` is missing
