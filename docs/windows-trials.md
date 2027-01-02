# What still has to be tried on Windows

odial for Windows is built and reviewed, and its tests pass. What is listed here needs a finger on the touchpad, somebody at the screen, an administrator or other devices, and has not been tried yet. The design of each change is in `openspec/changes/archive`.

Tick what works. If something does not work, start an OpenSpec change for it with a failing test.

## Touchpad and actions (`read-windows-touchpad`, `prepare-for-windows`)

- [x] Turn the volume and the brightness to about the middle and to both ends. The numbers follow your finger without jumping back, and at the end they are the same as in the quick settings of Windows.
- [ ] Take over the group "Programs" from the example in the configuration file, and start the calculator with it. It opens in front of the other windows, and no black window appears.
- [ ] Add functions to the configuration file that send Shift + Right (`KEY_LEFTSHIFT`, `KEY_RIGHT`), the middle mouse button (`BTN_MIDDLE`) and, if you have the German keyboard layout, `KEY_LEFTBRACE`. With Num Lock on, they mark text letter by letter, open a link in one new tab for each step, and type "ü".
- [ ] Switch the touchpad off in the settings of Windows and touch the dial, then switch it on again. Nothing happens while it is off, and afterwards the dial works without starting odial again.

## Pointer, active window and lock (`follow-windows-desktop`)

What differs from this also has to be corrected in the README, section "Windows".

GitHub tries the pointer, taps, a press that ends on the dial, another mouse, a killed odial and the menu of the program in front with a virtual touchpad, so these are not listed here.

- [ ] Rest your palm on the dial and use another mouse. Its pointer stands still, its wheel works, and it moves again when you lift your hand. Note if the palm disturbs you in daily use.
- [ ] Switch the dial on, lock the screen with Win + L, and turn at the picture and at the password field. Nothing happens; after unlocking, the dial is on if its light is, but only comes to the screen when you touch it.
- [x] Switch the dial on and leave the laptop alone until it sleeps, then wake it up. While the picture with the clock is shown, turning does nothing and no dial appears, but a swipe can still switch the light, because the driver of ASUS does that. When the picture is gone, the dial is on if its light is. Try it once with all windows minimised, too (`pause-at-lock-picture`).
- [ ] Turn the dial, meanwhile open a program as administrator with the keyboard (Windows key, its name, Ctrl + Shift + Enter), and go back with another mouse. The dial does nothing during the question and in that program; afterwards it works, the mouse moves, and no key is stuck.
- [ ] Give the File Explorer a menu, open a folder and another app in front of it, and start odial again. Then click on the folder and turn the dial, and do the same with the taskbar. The dial has the menu of the folder at the first click, and on the taskbar the one for all other apps (`notice-missed-windows`). If `odial.log` with `ODIAL_LOG=odial=debug` says "Windows has not told that another window is active" each time at the first click, Windows 11 leaves these out like the server of GitHub.
- [ ] Start odial after a restart, and use it after a night of sleep. Each time the dial is on if its light is, and a swipe switches both.
- [ ] Type `Get-Process odial | Sort-Object CPU | Select-Object -Last 1 | Stop-Process` in PowerShell while odial runs from sign-in. After about three seconds the dial works again.
- [ ] In PowerShell as administrator, type `Start-Service ASUSDialService` while odial's dial is on, and later `Stop-Service ASUSDialService`. Within three seconds odial's dial goes off and `odial.log` names the service, then it works again; while the service is stopped, nothing of ASUS appears when you swipe or turn.
- [x] If you have a second account, change to it with "Switch user" while the dial is on. The dial does nothing in the first account until you are back there.

## Starting and ending (`connect-windows-programs`)

- [ ] Press Win + R and start `odial.exe --session`, with the whole path of the file. No terminal opens. Switch the dial on, sign out and in: Windows did not wait for odial, and `odial-session.log` ends with "stopping" and "stopped", without a failure or a new start.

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

## Smaller changes (`switch-by-swipe`, `show-values-at-once`, `menu-for-edge`, `settings-by-holding-on-windows`, `add-modifier-keys`, `explain-modifier-keys`)

- [ ] Turn each function of the menu for Edge in Edge: it scrolls, switches tabs, zooms, and changes the volume.
- [ ] Hold the centre of the dial for a second while the settings are closed, behind another window, and minimised. They come to the front each time. While they are minimised, the dial leaves the screen after a few seconds.
- [ ] Hold the centre in a program that has no menu, best one that is not in the Start menu, such as a game. The settings ask whether to add it, and its menu then works there.
- [x] Give functions the keys Shift, Ctrl and Alt in the settings, hold each one and turn: the volume changes with each, and Ctrl undoes in the editor without typing a letter. The menu names the keys, an open function does not, and typing capital letters does not bring the dial to the screen.
- [ ] In the settings of Windows, under Accessibility and Keyboard, switch on the keyboard shortcuts for Sticky keys and Filter keys, if they are off. Give Scroll the key Shift, press Shift five times and turn a little each time, and then hold the right Shift for ten seconds while you turn. If Windows asks whether to use Sticky keys or Filter keys, the README has to say so. Switch the shortcuts back afterwards.

## Radial menus (`radial-menu-on-windows`)

- [x] On a page in Firefox with a round menu that opens while Q is held: **Cursor** picks the entry in the middle of the window, **Mouse** picks it around the cursor and brings the cursor back, and with a hidden cursor the view does not turn along.
- [ ] In a game with a weapon wheel, add **Radial menu** with its key and **Cursor**. Touch the ring, slide to an entry and lift: the game takes it. Turn several times, fast and slowly: the cursor stays on its circle around the middle of the window.
- [ ] In a game that hides the cursor, do the same with **Mouse**. Turn several times and stop where you began: the same entry is marked. Note if the view turns along with your finger, because such a game also gets the movement of the finger itself.
- [ ] In Blender, use **Mouse** with the key Z and **Bring the cursor back afterwards**. The entry where your finger is gets picked, and the cursor is back where it was, also close to the edge of the screen.
- [x] In Blender, open **View** on the dial with the cursor over the 3D view, slide to an entry and lift: Blender shows that view (`blender-radial-menu`). Tried with Blender 5.3.1 from the Microsoft Store.
- [x] The same with the cursor near an edge of the 3D view, but not on a toolbar: the entry where your finger is gets picked, and the cursor is back. Tried with Blender 5.3.1 from the Microsoft Store; which edges, was not noted.
- [ ] The same with each of the eight entries of **View**, at all four edges and in a corner.
- [ ] Add Blender from the Microsoft Store from the list in the settings, and not while it is in front. Its menu is probably not used then, because its window has another id.
- [x] Hold the menu open and press Ctrl + Shift + Esc, so that the Task Manager comes to the front. Lift, and go back: the key is not stuck. Tried with the page in Firefox.
- [ ] Type `Start-Sleep 10; Start-Process notepad -Verb RunAs` in PowerShell, go to the game and hold the menu open until Windows asks for an administrator. Lift, and choose **No**: the key is not stuck.
- [ ] Hold the menu open and end `odial.exe` in the Task Manager. After about three seconds, the key is up again and the dial works.
- [ ] Write a function with `wheel = { hold = "BTN_TL" }` into the file, as it could come from Linux. The settings say that it only works on Linux, `odial.log` names it once, and a touch of the ring does nothing.

## Dial of Windows (`take-dial-from-windows`)

- [x] Turn in the menu of the dial over a window that can scroll, such as a long page in the browser: the dial highlights its functions, and the page stands still.
- [x] Hold the centre for a second: the settings open, and the round menu of Windows with Volume, Scroll and Undo does not. Hold it again and keep the finger there for three more seconds: still no round menu.
- [x] Tap the centre a few times: only odial reacts.
- [x] Go to another window and turn again: that one does not scroll either.
- [ ] Give a function the shortcut for the next window or tab, and turn slowly on: what comes to the front does not scroll by itself.
- [ ] Turn quickly through several windows or tabs without lifting the finger, also two with the same title: a moment later, none of them scrolls.
- [ ] Use the dial in an app that supports the Surface Dial, such as Photoshop: only odial reacts.
- [x] Turn and press Alt+Tab with the other hand: the window that comes to the front does not go on scrolling.
- [x] Begin to turn just beside the ring, over a window that can scroll, also after going to another window and after swiping the dial off and on: odial does nothing, and neither does Windows.
- [ ] The same with two fingers, and after locking the screen and signing in again.
- [ ] Let the laptop sleep for some minutes with the dial on, and wake it up. Turn beside the ring first: nothing scrolls, also if no lock picture came.
- [ ] Turn the dial over a long text in a PowerShell that runs as administrator. Note if Windows scrolls, because odial cannot react there.
- [ ] End odial and turn with the light on: now Windows scrolls. Start odial again, and it stops.

## Dial of Windows in an app (`windows-dial-in-apps`)

- [x] In the settings, open a browser and switch **Use the Windows dial in this app** on. Go to the browser with a long page and turn: the page scrolls, and odial's dial does not appear. Tried with Edge.
- [x] Hold the centre there: the round menu of Windows opens, and the settings of odial do not.
- [x] Go to another app and turn: only odial reacts. Go back to the browser: only Windows does.
- [ ] The same with an app from the Store, and with one that supports the Surface Dial.

## Installer (`install-on-windows`)

All of this was tried before 0.5.0. The whole list for a release is in [releasing.md](releasing.md).

- [x] Look at the three programs in the Explorer, in the light and in the dark mode. Each one has the icon of odial, also in small sizes.
- [x] End the odial that you have used so far, and open Setup with a double click. It asks for an administrator, offers to switch the dial of ASUS off, and says on its last page how to start. odial runs after it, and the Task Manager shows it without the rights of an administrator.
- [x] Restart. odial runs, the dial of ASUS does not, and the pointer, scrolling with two fingers and the other functions of ASUS work as before.
- [x] Switch odial off under **Startup Apps** and restart: it does not run. Switch it on again, and it is back after the next restart.
- [x] Open the settings, change something without saving, and open Setup again. It waits for your answer. With "Cancel", nothing is changed and odial still runs. It does not offer again to switch the dial of ASUS off.
- [x] Type `& "C:\Program Files\odial\odial.exe" --session; $LASTEXITCODE` in a PowerShell that runs as administrator. It says why it does not start, and the number is 2.
- [x] Install, use and update odial from a second account without the rights of an administrator.
- [x] Remove odial in the settings of Windows. The dial of ASUS works again, at the latest after signing in again, and your menus in `%APPDATA%\odial` are still there.

## Linux

The work for Windows moved code that Linux uses, too. The tests pass there, also in the virtual machine, but nobody has tried 0.5.0 on a real touchpad with Linux.

- [ ] Switch the dial on and off with the swipe, turn the ring, and use a function while you hold its key. The light, the dial on the screen and the pointer behave as in 0.4.0.
