# What still has to be tried on Windows

odial for Windows is built and reviewed, and its tests pass. What is listed here needs a finger on the touchpad, somebody at the screen, an administrator or other devices, and has not been tried yet. The design of each change is in `openspec/changes/archive`.

Tick what works. If something does not work, start an OpenSpec change for it with a failing test.

## Touchpad and actions (`read-windows-touchpad`, `prepare-for-windows`)

- [ ] Turn the volume and the brightness to about the middle and to both ends. The dial shows the same numbers as the quick settings of Windows.
- [ ] Take over the group "Programs" from the example in the configuration file, and start the calculator with it. It opens in front of the other windows, and no black window appears.
- [ ] Add functions to the configuration file that send Shift + Right (`KEY_LEFTSHIFT`, `KEY_RIGHT`), the middle mouse button (`BTN_MIDDLE`) and, if you have the German keyboard layout, `KEY_LEFTBRACE`. With Num Lock on, they mark text letter by letter, open a link in one new tab for each step, and type "ü".
- [ ] Switch the touchpad off in the settings of Windows and touch the dial, then switch it on again. Nothing happens while it is off, and afterwards the dial works without starting odial again.

## Pointer, active window and lock (`follow-windows-desktop`)

What differs from this also has to be corrected in the README, section "Windows".

- [ ] Put the pointer on a link, turn a full circle, and tap 20 times on the centre and 20 times at the edge of the dial. The pointer stays where it is and nothing is clicked; beside the dial it moves as always.
- [ ] Press the touchpad down beside the dial, slide onto the dial and let go there. No mouse button stays pressed: moving the pointer afterwards marks or drags nothing.
- [ ] Rest a finger, and once your palm, on the dial and use another mouse. Its pointer stands still, its wheel works, and it moves again when you lift your hand. Note if the palm disturbs you in daily use.
- [ ] Switch the dial on, lock the screen with Win + L, and turn at the picture and at the password field. Nothing happens; after unlocking, the dial is on if its light is.
- [ ] Turn the dial, meanwhile open a program as administrator with the keyboard (Windows key, its name, Ctrl + Shift + Enter), and go back with another mouse. The dial does nothing during the question and in that program; afterwards it works, the mouse moves, and no key is stuck.
- [ ] Give the File Explorer a menu, then change between it, Firefox with several tabs, an app from the Store, the settings of Windows, the desktop and the taskbar. The dial always has the menu of the app in front, and on the desktop and the taskbar the one for all other apps.
- [ ] Start odial after a restart, and use it after a night of sleep. Each time the dial is on if its light is, and a swipe switches both.
- [ ] Type `Start-Sleep 5; Get-Process odial | Sort-Object CPU | Select-Object -Last 1 | Stop-Process` in PowerShell, and rest a finger on the dial within the five seconds. When odial ends, another mouse moves the pointer at once although the finger is still there, and after about three seconds the dial works again.
- [ ] In PowerShell as administrator, type `Start-Service ASUSDialService` while odial's dial is on, and later `Stop-Service ASUSDialService`. Within three seconds odial's dial goes off and `odial.log` names the service, then it works again; while the service is stopped, nothing of ASUS appears when you swipe or turn.
- [ ] If you have a second account, change to it with "Switch user" while the dial is on. The dial does nothing in the first account until you are back there.

## Starting and ending (`connect-windows-programs`)

- [ ] Press Win + R and start `odial.exe --session`, with the whole path of the file. No terminal opens. Switch the dial on, sign out and in: Windows did not wait for odial, and `odial-session.log` ends with "stopping" and "stopped", without a failure or a new start.

## Dial on the screen (`show-dial-on-windows`)

## Settings window (`open-settings-on-windows`)

## Smaller changes (`switch-by-swipe`, `show-values-at-once`, `menu-for-edge`, `settings-by-holding-on-windows`)
