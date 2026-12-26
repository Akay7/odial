# What still has to be tried on Windows

odial for Windows is built and reviewed, and its tests pass. What is listed here needs a finger on the touchpad, somebody at the screen, an administrator or other devices, and has not been tried yet. The design of each change is in `openspec/changes/archive`.

Tick what works. If something does not work, start an OpenSpec change for it with a failing test.

## Touchpad and actions (`read-windows-touchpad`, `prepare-for-windows`)

## Pointer, active window and lock (`follow-windows-desktop`)

## Starting and ending (`connect-windows-programs`)

## Dial on the screen (`show-dial-on-windows`)

- [ ] Drag the dial quickly with the mouse, also against the edges of the screen. It keeps up with the mouse, stops at the edges, and stays where you drop it.
- [ ] Open the settings of odial and let the dial show beside them. In the settings of Windows, change the accent colour, switch to the light mode, and then to a contrast theme. The dial and the window follow within a second, and everything can be read. Change it back afterwards.
- [ ] Make a second desktop with Win + Ctrl + D and touch the dial there. It appears, and it is not among the windows of Alt + Tab.
- [ ] Connect a second screen, best with another scale. The dial appears on the screen of the window in use and is sharp on both. If you unplug that screen while it shows the dial, the dial moves to the other one.
- [ ] Once GitHub runs the checks for Windows: let it run `cargo test -p odial-display --test window -- --nocapture`. It should not say "skipped: no desktop".

## Settings window (`open-settings-on-windows`)

- [ ] Click on the dial on the screen while another program is in front. The settings open in front of it, with the menu for that program, and the dial stays. Cover the window or minimise it and click again: the same window is back, with what you have entered.
- [ ] Move a function up without saving. The dial shows the new order at once, and the old one again after closing with **Don't save**.
- [ ] Change something, minimise the window, and close it with a right click in the taskbar. It comes back and asks whether to save.
- [ ] Record Ctrl + Shift + Z, AltGr + E and a volume key as shortcuts: they are shown as pressed. Then try Win + Tab, Win + D and Win + Shift + S: the old shortcut stays, and the window says what to do instead.
- [ ] Add Firefox, the File Explorer and an app from the Microsoft Store. Each menu shows while its program is in front, and each function does what it says.
- [ ] Put the settings over the dial and switch between programs, also with Alt + Tab, the taskbar, and a window such as "Save as". What you use is in front, and the settings cover the dial only while you use them.
- [ ] End odial with `.\odial --stop` in its folder, then change and save something in the settings. The dial works again.
- [ ] In PowerShell as administrator, start the dial of ASUS with `Start-Service ASUSDialService` and open the settings. A bar says why odial does not react. Stop it as the bar says and go back to the window: the bar is gone.
- [ ] Restart the computer and open the settings right after signing in, in dark mode. The window is there after about a second, without a white flash. The names of the apps may come a little later.
- [ ] In Git Bash, type `ODIAL_TAKE_FOCUS=1 cargo test --workspace --test program --test settings_window` and touch nothing until it ends, after some seconds. No test fails.

## Smaller changes (`switch-by-swipe`, `show-values-at-once`, `menu-for-edge`, `settings-by-holding-on-windows`)

- [ ] Turn the brightness. The number follows your finger without jumping back, and at the end it is the same as in the settings of Windows.
- [ ] Turn each function of the menu for Edge in Edge: it scrolls, switches tabs, zooms, and changes the volume.
- [ ] Hold the centre of the dial for a second while the settings are closed, behind another window, and minimised. They come to the front each time. While they are minimised, the dial leaves the screen after a few seconds.
- [ ] Hold the centre in a program that has no menu, best one that is not in the Start menu, such as a game. The settings ask whether to add it, and its menu then works there.
- [ ] Lock the screen while the dial is on, and unlock it. The dial works, but only comes to the screen when you touch it.
