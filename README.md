# odial

[![openSUSE package build](https://build.opensuse.org/projects/home:Crazyrussian/packages/odial/badge.svg?type=default)](https://build.opensuse.org/package/show/home:Crazyrussian/odial)

An open DialPad driver for ASUS laptops on Linux and Windows 11.

Some ASUS touchpads have a dial printed in the corner. odial makes it work: turn it to scroll or to change the volume or brightness, or give it other functions for each application.

## Supported hardware and desktop

- **Laptops:** ProArt PX13 and P16 with touchpad `2808:0220`, `2808:0234`, `2808:0357`, `093A:3013` or `093A:3014`. Development happens on the PX13 HN7306EAC (`2808:0357`); the others use the layout that the Python driver lists for them and have not been tried with odial. Any other ASUS touchpad needs a `[layout]` section and its own udev rule, with `GROUP="odial", MODE="0660"` as in [dist/70-odial.rules](dist/70-odial.rules).
- **Linux:** KDE Plasma 6 on Wayland. Elsewhere the dial turns, but the pointer moves along with it and there are no functions per application.
- **Windows:** Windows 11 24H2 or newer, on the ProArt PX13. See [Windows](#windows).

This is an early version. See [docs/features.md](docs/features.md) for what is planned.

## The three programs

odial is installed, updated and removed as a whole, but it consists of three programs:

| Program | What it does | When it runs | Access to the touchpad |
|---|---|---|---|
| `odial` | The driver: reads the dial, presses keys, scrolls and starts commands | From login on | Yes |
| `odial-display` | Draws the dial on the screen | From login on | No |
| `odial-settings` | The window **odial settings** | Only while it is open | No |

They are separate so that only the driver gets access to the devices. Drawing windows takes a lot of code, and none of it needs that access. The driver also works without the other two: you then do not see the dial on the screen, and edit the configuration file yourself.

Each program has [its own licence terms](#credits-and-license).

## Install

This is about Linux. For Windows, see [Install on Windows](#install-on-windows).

Once per computer, an administrator installs odial. After that, every account can use it without installing anything.

If you use `asus-dialpad-driver`, stop it and disable its services first: both drivers would react to every touch.

### openSUSE Tumbleweed

If you installed odial by hand before, [remove](#remove) that first. Otherwise the old copy keeps running instead of the package.

```sh
sudo zypper addrepo --refresh https://download.opensuse.org/repositories/home:/Crazyrussian/openSUSE_Tumbleweed/home:Crazyrussian.repo
sudo zypper refresh
sudo zypper install odial
sudo systemctl --global enable odial odial-display
```

Then reboot. Updates come with the system's, and also need a reboot, or `systemctl --user restart odial odial-display` if you are the only one logged in.

### By hand

You need Rust 1.89 or newer. Or unpack the archive of a [release](https://github.com/Akay7/odial/releases) and run the commands in its folder, without the `cargo build` lines; its programs need glibc 2.39 or newer.

```sh
cargo build --release
cargo build --release -p odial-display
cargo build --release -p odial-settings

# The group that may open the touchpad, its light and the virtual input device
sudo groupadd --force --system odial
sudo install -Dm644 dist/70-odial.rules /etc/udev/rules.d/70-odial.rules
echo uinput | sudo tee /etc/modules-load.d/odial.conf

# The program, which gets that group when it starts
sudo install -D --owner=root --group=odial --mode=2755 target/release/odial /usr/local/bin/odial

# The dial on the screen, which needs no special rights
sudo install -Dm755 target/release/odial-display /usr/local/bin/odial-display

# The settings window, with its entry among the programs
sudo install -Dm755 target/release/odial-settings /usr/local/bin/odial-settings
sudo install -Dm644 -t /usr/local/share/applications dist/odial-settings.desktop

# Start the first two when someone logs in
sudo install -Dm644 -t /etc/systemd/user dist/odial.service dist/odial-display.service
sudo systemctl --global enable odial odial-display
```

Then reboot. Do not skip that: access that was given to the devices before, by hand or by older rules, can stay until then.

**Do not add anyone to the group `odial`.** It has no members on purpose: all programs of that account would get the access too.

To update, build again, repeat the commands above and reboot, so that every account gets the new version. If only the programs changed and you are the only one logged in, installing them and running `systemctl --user restart odial odial-display` is enough.

### Accounts

- odial starts when an account logs in to its desktop. An account that does not want that runs `systemctl --user mask --now odial odial-display`, and can still start `odial` by hand like any other program.
- Each account has its own configuration, see "Configure". Without one, the defaults apply.
- The dial belongs to whoever is at the screen. When you switch users, your odial pauses until you are back, so it does not react to someone else's touches.
- The dial also works while your own screen is locked, including functions that start commands.

### Who can use the devices

- **Touchpad and light:** only odial, besides the system itself. Your other programs cannot open them. This includes the Python driver; to go back to it, remove odial first.
- **Virtual input device (`/dev/uinput`):** odial's rules open it only to odial. Other packages may open it to every program you run; KDE Connect and Steam do. odial leaves that alone, because they need it.

Check with `getfacl /dev/input/event* /dev/hidraw* /dev/uinput`: a line with your name means that all your programs can open that device.

odial opens the devices when it starts and then gives the group up. Commands that you start from the dial do not get the access, and other programs cannot take the open devices from odial.

Your other programs can still start odial or change your odial configuration, as with any program of yours. In that way they could learn how you use the dial, and change what it does. They cannot make it react to the rest of the touchpad: on the touchpads listed above, an installed odial ignores the `[layout]` section.

## Use

1. Swipe from the icon in the top right corner a little towards the centre of the touchpad. The dial on the touchpad lights up, and the dial appears on the screen.
2. Slide along the ring to pick a function: Scroll, Volume or Brightness. Start with your finger inside the dial: touches that start outside move the pointer as usual.
3. Press the centre briefly to open the highlighted function, then turn. Holding it for a second opens [the settings](#configure) instead. A function that has only a `press` action, such as starting a program, runs instead, and nothing is highlighted any more.
4. With a function open, press the centre to go back to the menu. With nothing highlighted there, one more press closes the dial on the screen. The light stays on, and the centre or the ring opens the dial again.

With a single function that can be turned there is no menu: turning uses it right away, and the centre runs its `press` action, if it has one, and closes the dial. A single function that has only a `press` action is a menu like any other: highlight it on the ring, then press the centre.

A function can also be a group, such as "Programs" with several programs to start. Press the centre on it to see its functions, and use them in the same way. With nothing highlighted in the group, the centre goes back to the main menu.

With a key, a function is there without the menu: hold Shift and turn for the volume, for example. You [choose the keys](#turning-with-a-key-held) yourself.

The dial also leaves the screen when you have not touched it for five seconds. Touch the ring or press the centre to bring it back. A function that was open still is, unless you have changed to an app with another menu. To change the time, or to let the dial stay, open [the settings](#configure) and choose **Dial on the screen**. While the settings window is open and not minimised, the dial stays.

Do step 1 again to switch the dial off. To let it also switch off by itself when you do not touch the touchpad for a while, set `idle_timeout` in the [configuration file](#configure). Up to version 0.4 that happened after two minutes, so a file that you have copied from there can still have `idle_timeout = 120`; delete that line if the dial should stay on. The old settings `swipe` and `activation_time` have no effect any more.

## Configure

Click on the dial on the screen, hold its centre on the touchpad for a second, or open **odial settings** from the program menu, to give an app its own dial menu, or to change the menu for all other apps. Common programs start with a ready-made menu, and the search can be limited to them. If an app is not in the search, such as a game, start it and hold the centre of the dial: the settings then ask whether to add it. This also works while the game has the mouse. **Rename** gives an app another name in the list. Add functions from the ready-made list, or make your own by pressing the keys for turning right and left. **Add group** puts several functions behind one entry of the menu. **Save** makes odial use the changes at once.

**Reset to default** brings back the menu that odial came with, for all other apps and for each app with a ready-made menu. What you added there is gone then. On the page of a ready-made function, such as Volume, the same button only resets this function, with its key. Without a default there is no such button. As with every change to a menu, nothing is final before **Save**.

The window opens on the menu of the app that you used last. While you work in it, the dial has the menu that you have chosen there, with every change before you save it, so you can try it. If you change to another app, the dial has the menu for that one, also with your changes. A dot marks the apps whose menu is not saved, and the window names them beside **Save**. **Save** keeps the changes; if you close the window without saving, the dial goes back to the saved menus. A new group is on the dial as soon as it has a function.

The dial stays on the screen while the settings window is open, also beside or behind others. On KDE Plasma and on Windows it leaves as usual while that window is minimised. If the window is minimised or behind others there, a click on the dial or holding its centre brings it back, with the menu of the app that you are in now.

There are such menus for Firefox, Chrome and Chromium, Microsoft Edge, Thunderbird, LibreOffice Writer, Calc and Impress, Shotcut, Kdenlive, Blender, GIMP, Krita, Inkscape, FreeCAD, Audacity, MuseScore, VLC, mpv, Okular, and Visual Studio Code with its open-source builds. They use the default shortcuts of these programs, so change them here if you have changed them there. Click into the picture, page or timeline before you turn the dial: some keys, such as the brackets for the brush size, are typed while a text field is active. The dial presses keys by their place on a US keyboard. If letters or brackets are elsewhere on yours, as on a German one, check functions such as **Undo and redo**, **Brush size** and **View**, and record the keys again where needed.

The menu for Blender also has **View**, a [radial menu](#radial-menus-of-apps-and-games). With the cursor over the 3D view, open it, touch the ring, slide to a side, the camera or what is selected, and lift. The dial is not on the screen meanwhile, because Blender shows its own menu. On a toolbar or a header, Blender does not open this menu. On Linux, also keep the cursor away from the edges of Blender's window, because the menu is not around the cursor there. After a very short touch, the menu stays open: click on an entry, or close it with Esc. A press on the centre of the dial leaves **View**. If you have added Blender before, **Reset to default** in its menu brings **View**, but takes your own changes there away.

On the tab **Dial on the screen** you choose after how many seconds an unused dial leaves the screen, or that it stays, one of two sizes, and one of five styles:

| Style | Looks like |
|---|---|
| Classic | Dark and flat |
| Dusk | A raised centre, shades of slate, and amber for the selected function |
| KDE colours | The colour scheme of your desktop |
| Light | Light colours and a soft shadow |
| Minimal | Only a thin ring, the icons and the name on a small dark label |

The size **Compact** makes any of them a third smaller. Changes on this tab are saved and used at once, without **Save**, so you see them on the dial if it is on the screen. Changes to menus still wait for **Save**. After choosing another colour scheme in KDE, run `systemctl --user reload odial-display` or log in again. You can also switch the picture off on this tab, or for a single app in its menu, for example for a game that shows itself what you choose. The dial on the touchpad, its light and all functions then work as before, but you do not see which function you pick, and you open the settings from the program menu. If the dial is only in the way for one function, switch off **Show the dial on the screen while this is used** on the page of that function. If the app has a menu, you still see that.

Everything else is in a file, which you can also edit yourself; the window keeps what it does not show, and your comments, except those that belong to something you delete.

Every account has its own file, `~/.config/odial/config.toml`. Start from a copy of the defaults; the file explains every setting. The openSUSE package has it in `/usr/share/doc/packages/odial/default.toml`, otherwise it is in `config`:

```sh
install -Dm644 config/default.toml ~/.config/odial/config.toml
```

For example, this gives Kate and VS Code one function, which is open right away:

```toml
[[app]]
match = ["kate", "code"]

[[app.function]]
title = "Undo"
clockwise = { keys = ["KEY_LEFTCTRL", "KEY_LEFTSHIFT", "KEY_Z"] }
counterclockwise = { keys = ["KEY_LEFTCTRL", "KEY_Z"] }
```

`match` looks for the text everywhere in the class of the window and in the path of the program, so "code" is also found in "Encoder". After `=` it has to be the whole class or the whole name of the program's file: `match = ["=code"]`.

Check the file and apply it:

```sh
odial --check && systemctl --user reload odial odial-display
```

The dial stays on, and a changed menu starts at its beginning. If the file has a mistake, odial goes on with the old configuration, and `journalctl --user -u odial` names the problem. A setting that this version does not know, such as one of a later version or a misspelled one, is skipped; the log and the settings window name it. If odial has already ended because of a mistake, correct it and use `restart` instead of `reload`. The dial on the screen gets a new style at once, but a new `position` or `margin` counts from the next time it appears.

### Turning with a key held

A function that can be turned can have one of the keys Shift, Ctrl and Alt. Hold the key and turn, and the dial uses that function at once, whatever it shows. Let the key go, and what was there before is back. The function also stays in the menu. No function has a key until you choose one, in the settings under **With a key held** or in the file:

```toml
[[default.function]]
title = "Volume"
clockwise = { keys = ["KEY_VOLUMEUP"] }
counterclockwise = { keys = ["KEY_VOLUMEDOWN"] }
modifier = "shift"  # or "ctrl" or "alt"
```

You need not remember the keys. When the menu opens, the centre of the dial on the screen lists them: "Hold and turn", and for example Volume with the key Shift. If you go to a function in the menu that has a key, the centre says "or hold" and which one.

A key in the menu for all other apps also works in apps with a menu of their own, unless a function there has the same key. While you hold two of the keys, the dial works as without them, and AltGr does not count.

The app gets the held key together with what the dial does, as with a real wheel or keyboard. So the key has to fit:

- **Scrolling:** any key, but most apps scroll sideways with Shift and zoom with Ctrl.
- **Shortcuts:** a key that belongs to the shortcut, such as Ctrl for Ctrl + Z. With Shift, the app would get Ctrl + Shift + Z.
- **Volume, brightness and media player:** any key. On KDE Plasma, Shift makes steps of 1 % for the volume and the brightness, because Plasma has shortcuts for that. A shortcut of your own for the held key and, for example, Volume Up also comes first.
- **Commands:** any key.

Shift and Ctrl are better than Alt: some apps go to their menu bar when Alt is released.

On Linux this needs KDE Plasma 6.6 or newer. Elsewhere, such a function only works from the menu, the dial names no keys, and the log says so. odial does not read the keyboard for this. It only asks the desktop whether one of the three keys is held, and only if a function has a key.

### Radial menus of apps and games

Many games and some apps have a round menu, for example for weapons, tools or buildings: you hold a button, point in a direction and let go. Others call it a pie menu or a wheel. On KDE Plasma and on Windows, the ring of the touchpad can point in it. Touch the ring, and odial holds the button. Slide to what you want, and odial points there. Lift the finger, and the app takes it. A short touch only taps the button.

To set it up, start the app or game, hold the centre of the dial for a second and add it. Then choose **Add function** and **Radial menu**, and:

- **Opens with:** the button that opens the menu there. Record a key, or choose a button of the mouse from the list. On Linux, the list also has the buttons of an Xbox controller. If you have changed it in the app, take the one that you have there.
- **Points with:** where the menu opens decides. **Cursor** is for a menu in the middle of the window, as in many games. **Mouse** is for a menu that opens at the cursor, as in Blender, and for games that hide the cursor. On Linux, there are also the two sticks of a controller, which usually fit one of its buttons.
- **Distance:** how far the cursor or the mouse goes. If nothing is picked, try a larger one.
- **Bring the cursor back afterwards:** only with **Mouse**. The cursor then returns to where it was. Leave it off in games that hide the cursor, because it would turn the view.

You can try each change in the app before you save it. With only this function, the menu is there as soon as you touch the ring. With others, you first open it from the menu of the dial like them. The centre works as always. If the dial on the screen covers the menu or is below the cursor, where it takes the clicks, drag it to another place, or switch off **Show the dial on the screen while this is used**.

In the file, it looks like this:

```toml
[[app]]
name = "My game"
match = ["steam_app_123"]

[[app.function]]
title = "Weapons"
wheel = { hold = "KEY_TAB" }
# wheel = { hold = "BTN_MIDDLE", aim = "mouse", reach = 300 }
# wheel = { hold = "BTN_TL", aim = "right-stick" }  # LB, only on Linux
# wheel = { hold = "KEY_Z", aim = "mouse", back = true }  # the menu for shading in Blender
```

- **In games, only use it if you play alone.** Protection against cheating in multiplayer games can take it for a forbidden program, and ban you.
- On Linux, odial adds a virtual controller to the computer, as long as a radial menu in your configuration needs one. All games see it. Start the game after you have set the menu up, because many only look for controllers then. If a game shows the buttons of a controller or ignores your mouse because of it, use a key and the cursor.
- On Windows, a function with a button or a stick of a controller does nothing, and `odial.log` names it. Games there only see a controller that a driver adds, and odial needs no drivers. Use a key with the cursor or the mouse, which most games take as well.
- The menu has to open with a button that you hold. Menus that stay open after one press and need a click do not work.

On Windows, the distance grows with the scale of the screen, except with **Mouse** in a game that hides the cursor. If the mouse goes too far there, choose a smaller distance, or switch **Enhance pointer precision** off in the settings of Windows.

## On-screen dial

`odial-display` shows the menu, the open function and its value while the dial is open, and which keys you can [hold to use a function at once](#turning-with-a-key-held). It floats above the other windows and never takes the focus. Click on it to open the settings, or drag it with the left mouse button to another place, where it then stays. On KDE Plasma the settings window covers the dial while you work in it, and a click on either brings that one to the front; on other desktops the dial can be on top, so drag it aside. If it has disappeared meanwhile, touch the dial first. Until you drag it, the `[display]` section of the configuration says where it appears; to go back to that, delete `~/.local/state/odial/display-place` and restart `odial-display`.

It needs a desktop with the layer-shell protocol. KDE Plasma, Sway and Hyprland have it, GNOME does not. The dial works without it, but you do not see which function you pick. The same is true if you switch the picture off in the settings.

It replaces `dialpad_ui.py` of the Python project, which does not work with odial any more.

## If something is wrong

- `journalctl --user -u odial` shows what odial is doing. For more detail, run `ODIAL_LOG=odial=debug odial` in a terminal after stopping the service. The installed odial never logs touches, because any program could read them that way.
- **"may not open /dev/input/…" or "cannot create a virtual device":** you started a copy of the program instead of the installed one, the installed file lost its group, or the udev rules are missing or not active yet. `ls -l $(which odial)` must start with `-rwxr-sr-x` and show `root odial`. Install odial again as above and reboot.
- **Nothing appears on the screen:** see whether **odial settings** → **Dial on the screen** has it switched off, or the menu of the app that you use. If not, `systemctl --user status odial-display` shows whether the display runs and why not.
- **The touchpad stays off:** odial switches it off in KDE while you use the dial. Starting odial again switches it back on. You can also do it in System Settings → Mouse & Touchpad.

## Remove

The openSUSE package:

```sh
sudo systemctl --global disable odial odial-display
sudo zypper remove odial
```

An installation by hand:

```sh
systemctl --user stop odial odial-display
sudo systemctl --global disable odial odial-display
sudo rm /usr/local/bin/odial /usr/local/bin/odial-display /usr/local/bin/odial-settings
sudo rm /usr/local/share/applications/odial-settings.desktop
sudo rm /etc/systemd/user/odial.service /etc/systemd/user/odial-display.service
sudo rm /etc/udev/rules.d/70-odial.rules /etc/modules-load.d/odial.conf
sudo groupdel odial
```

Then reboot. That gives the devices their usual owners back and ends the odial of other accounts that are still logged in. Your configuration stays in `~/.config/odial`; odial's own state is in `~/.local/state/odial`.

## Windows

odial for Windows is new. It has only been tried on one ProArt PX13 so far, and [docs/windows-trials.md](docs/windows-trials.md) lists what is still to be tried.

### Install on Windows

You need a ProArt PX13 with Windows 11 24H2 or newer. `winver` shows your version. Once per computer, an administrator installs odial for all accounts.

1. Download `odial-<version>-x86_64-windows-setup.exe` from the [releases](https://github.com/Akay7/odial/releases).
2. If you like, compare the file with its checksum, see below.
3. Open it. Windows says that it protected your PC, because the file has no signature. Choose **More info**, then **Run anyway**. After that, Windows asks for an administrator.
4. If the dial of ASUS is on, Setup offers to switch it off. Leave that selected: odial waits as long as the dial of ASUS is on. [More about that](#the-dial-of-asus).

Then odial runs. Swipe from the icon in the corner of the touchpad a little towards its centre, and the dial lights up. **odial settings** is in the Start menu.

**The checksum** shows that the download is complete and the same file as in the release. Download the file that ends with `.sha256` too, open PowerShell and type this. It must say `True`:

```powershell
cd ~\Downloads
Get-Item odial-*-setup.exe | ForEach-Object { (Get-FileHash $_).Hash -eq (-split (Get-Content "$_.sha256"))[0] }
```

**Smart App Control** blocks programs without a signature, and then there is no **Run anyway**. You find it in Windows Security under **App & browser control**. While it is on, odial cannot be installed. Switching it off lowers the protection from all other programs too, and some versions of Windows cannot switch it on again without being installed anew.

If a virus scanner complains about odial, please [report it](https://github.com/Akay7/odial/issues).

**To update**, open the Setup of the new version. It ends odial, replaces it and starts it again. If the settings window has changes that are not saved, you are asked first. Other accounts that are signed in get the new odial at their next sign-in, unless they have switched that off.

### Accounts and the start on Windows

- odial starts for every account that signs in, without the rights of an administrator. Each account has its own configuration.
- If you do not want that for your account, switch off **Start odial when I sign in** in **odial settings**, under **Dial on the screen**. Or do it in PowerShell, `on` instead of `off` undoes it:

  ```powershell
  cd "C:\Program Files\odial"
  .\odial --autostart off
  ```

  **Startup Apps** in Windows still shows odial as on then, because it is about all accounts.

- An administrator can switch it off for all accounts under **Startup Apps**. In an account without these rights, Windows asks for the password of an administrator there. Search for that in the Start menu, or open **Apps**, **Startup** in the settings of Windows.
- **odial settings** says at the bottom of its window if odial does not start when you sign in, and under **Dial on the screen** why. If it is switched off for all accounts, a button there opens **Startup Apps**. Switching it on in **odial settings** also starts odial. An update leaves this setting as it is, and if odial runs while you update, it runs again afterwards.
- `.\odial --stop` in the same folder ends odial until the next sign-in. This starts it again before that, and so does every change that you save in **odial settings**:

  ```powershell
  cd "C:\Program Files\odial"
  Start-Process .\odial.exe --session -WindowStyle Hidden
  ```

- Windows lets every program that you run read the touchpad, so odial needs no special access for it.

### The dial of ASUS

The dial that ASUS shows on the screen comes from the service `ASUSDialService`. Only one program can react to the touchpad's dial, so odial waits while this service runs, and goes on by itself when it stops. The settings window and the log say so.

If you leave the offer of Setup selected, Setup does this and nothing else:

- It notes how the service starts, and whether it runs, under `HKEY_LOCAL_MACHINE\SOFTWARE\odial\AsusDial`.
- It sets the start of the service to "Disabled" and stops it.
- It ends the programs `AsusDialAgent.exe` and `AsusDial.exe`, which belong to that dial.

Removing odial puts the service back as it was, unless somebody has changed it meanwhile. The app of ASUS stays installed all the time, and so do the driver of the touchpad and its settings.

**To switch the dial of ASUS off yourself**, open PowerShell as administrator:

```powershell
Set-Service ASUSDialService -StartupType Disabled
Stop-Service ASUSDialService
```

Then click on another window: odial's dial does not react while this PowerShell is in front, as with every [program that runs as administrator](#use-and-configure-on-windows). If the dial of ASUS still appears, sign out and in again.

**To have it back**, with or without odial, also as administrator:

```powershell
Set-Service ASUSDialService -StartupType Automatic
Start-Service ASUSDialService
```

It appears again after a few seconds. If not, sign out and in again. With odial still installed, odial waits from then on.

This shows how it is now, without an administrator:

```powershell
Get-Service ASUSDialService | Select-Object Status, StartType
```

Leave the service `AsusDialPadService` on. It belongs to the driver of the touchpad, which switches the dial and its light.

**Windows reacts to this dial as well**, because that driver reports it as one like the Surface Dial: turning scrolls, and holding the centre opens a round menu with Volume, Scroll and Undo. So odial takes the dial from Windows while its light is on. This changes no setting and needs no administrator, and ends with odial. A real Surface Dial probably does nothing meanwhile, which has not been tried; to use it, swipe the dial of the touchpad off and go to another window once. When another window comes to the front while your finger turns, Windows can scroll for a moment.

**An app can keep the dial of Windows**, for example one that supports the Surface Dial, though none of those has been tried yet: open the app in the settings of odial and switch **Use the Windows dial in this app** on. Its functions leave the page and stay in the file. odial then does nothing while that app is active, and is back in the next one. Holding the centre opens the menu of Windows there, so open the settings of odial from the Start menu. If Windows does not react right after you have changed this, go to another window once.

**An update by ASUS** can switch the service on again. Then odial waits. Open Setup once more, which offers to switch it off again, or type the commands above.

### Use and configure on Windows

What is written above about [using](#use) and [configuring](#configure) odial also applies here, except for this:

- **Switching the dial on and off:** the driver of ASUS has a dial of its own, which the swipe from the corner icon switches together with the light, and odial goes along with it: its dial is on while the light is. So the dial never goes off by itself, and the setting `idle_timeout` has no effect. If the touchpad has another driver, odial switches the dial and the light itself, as on Linux.
- **Settings:** a click on the dial on the screen or **odial settings** in the Start menu opens the same window as on Linux, with the look of Windows 11 and the programs of your Start menu. The style with the colours of the desktop is called "Windows colours".
- **The file** is `%APPDATA%\odial\config.toml`. The first **Save** creates it, and `default.toml` in `C:\Program Files\odial` explains every setting. After changing it yourself, check and apply it:

  ```powershell
  cd "C:\Program Files\odial"
  .\odial --check
  .\odial --reload
  ```

- **If a menu does not apply:** the window of a few programs belongs to another file than their entry in the Start menu, as with Git Bash. Open the program and hold the centre of the dial. The settings then ask whether to add it, and save the right name.

- **Shortcuts that you cannot record:** Windows keeps many shortcuts with the Windows key for itself, and PrtScn. The settings then say so. Write such a shortcut into the file, where the Windows key is `KEY_LEFTMETA` and PrtScn is `KEY_SYSRQ`. This changes to another virtual desktop:

  ```toml
  [[app]]
  match = ["firefox"]

  [[app.function]]
  title = "Desktops"
  clockwise = { keys = ["KEY_LEFTCTRL", "KEY_LEFTMETA", "KEY_RIGHT"] }
  counterclockwise = { keys = ["KEY_LEFTCTRL", "KEY_LEFTMETA", "KEY_LEFT"] }
  ```

  In the window, functions with these shortcuts can be moved and renamed like all others.
- **Programs that run as administrator:** the dial does not work while one of them is active, because Windows keeps ordinary programs from controlling them. odial does not ask for these rights.
- **[Radial menus](#radial-menus-of-apps-and-games)** work as on KDE Plasma, except that there is no controller.
- **Other mice** stand still too while a finger is on the dial. Windows does not tell them from the touchpad.
- **A touchpad that is switched off** in the settings of Windows has no dial either. Windows can also do that by itself while a mouse is connected.
- **Pauses:** the dial only works for whoever is at the computer's own screen. It pauses while the screen is locked or shows the lock picture, and while Windows asks for an administrator. Afterwards it is on again if the light is.

### If something is wrong on Windows

- **odial settings** says so if the dial of ASUS keeps odial from working.
- The folder `%LOCALAPPDATA%\odial` has a log for each program. `odial.log` says what odial is doing, `odial-session.log` whether it was started, and `odial-display.log` why nothing appears on the screen. This shows the end of the first one:

  ```powershell
  Get-Content "$env:LOCALAPPDATA\odial\odial.log" -Tail 20 -Encoding UTF8
  ```

- If odial does not run, sign out and in again, or start it as shown [above](#accounts-and-the-start-on-windows). Also see whether **Start odial when I sign in** is switched on in **odial settings**.

### Remove from Windows

Open the settings of Windows, then **Apps**, **Installed apps**. Choose **Uninstall** for odial. That also brings the dial of ASUS back if Setup has switched it off. If the light of the dial is still on, a swipe from the corner icon switches it off.

What each account has set up stays. This deletes it for yours, with all menus and the logs:

```powershell
Remove-Item -Recurse "$env:APPDATA\odial", "$env:LOCALAPPDATA\odial"
```

## Development

[AGENTS.md](AGENTS.md) describes the workflow and the checks, [docs/releasing.md](docs/releasing.md) how versions and the openSUSE package are published.

## Credits and license

odial is an independent rewrite in Rust, inspired by [asus-dialpad-driver](https://github.com/asus-linux-drivers/asus-dialpad-driver). Thanks to its contributors, who worked out how the hardware is controlled and where the dial is on the touchpads.

odial is free software. You can redistribute it and modify it under the terms of the [GNU General Public License](LICENSE) (GPL) as published by the Free Software Foundation, either version 2 of the License, or (at your option) any later version. It comes without any warranty.

That applies to the source code of all three programs. A finished program also contains libraries by others, so its terms can be narrower:

| Finished program, on Linux and Windows | Licence | Why |
|---|---|---|
| `odial` | GPL 2 or later | Its libraries fit both versions |
| `odial-display` | GPL 2 or later | Its libraries fit both versions |
| `odial-settings` | GPL 3 or later | Some of its libraries are under the Apache License 2.0, which fits version 3 of the GPL but not version 2 |

On Linux, `odial-settings` also contains the font Cantarell, which stays under the SIL Open Font License 1.1. The texts of these other licences are in [LICENSES](LICENSES).

On Windows, `odial-display` also contains 25 icons from [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) by Microsoft, under the [MIT licence](display/icons/LICENSE). [SOURCES.md](display/icons/SOURCES.md) lists them.

This only matters if you pass odial on or build something from it. Using it has no conditions.

Releases, packages and the installer for Windows come with `THIRD-PARTY.txt`, which has the notices and licence texts of all libraries. If you pass on programs that you built yourself, add it: `packaging/notices.py > THIRD-PARTY.txt`.
