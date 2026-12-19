# odial

An open DialPad driver for ASUS laptops on Linux.

Some ASUS touchpads have a dial printed in the corner. odial makes it work: turn it to scroll or to change the volume or brightness, or give it other functions for each application.

## Supported hardware and desktop

- **Laptops:** ProArt PX13 and P16 with touchpad `2808:0220`, `2808:0234`, `2808:0357`, `093A:3013` or `093A:3014`. Development happens on the PX13 HN7306EAC (`2808:0357`); the others use the layout that the Python driver lists for them and have not been tried with odial. Any other ASUS touchpad needs a `[layout]` section and its own udev rule, with `GROUP="odial", MODE="0660"` as in [dist/70-odial.rules](dist/70-odial.rules).
- **Desktop:** KDE Plasma 6 on Wayland. Elsewhere the dial turns, but the pointer moves along with it and there are no functions per application.

This is an early version. See [docs/features.md](docs/features.md) for what is planned.

## Install

Once per computer, an administrator installs odial. After that, every account can use it without installing anything.

You need Rust 1.89 or newer. If you use `asus-dialpad-driver`, stop it and disable its services first: both drivers would react to every touch.

```sh
cargo build --release

# The group that may open the touchpad, its light and the virtual input device
sudo groupadd --force --system odial
sudo install -Dm644 dist/70-odial.rules /etc/udev/rules.d/70-odial.rules
echo uinput | sudo tee /etc/modules-load.d/odial.conf

# The program, which gets that group when it starts
sudo install -D --owner=root --group=odial --mode=2755 target/release/odial /usr/local/bin/odial

# Start it when someone logs in
sudo install -Dm644 dist/odial.service /etc/systemd/user/odial.service
sudo systemctl --global enable odial
```

Then reboot. Do not skip that: access that was given to the devices before, by hand or by older rules, can stay until then.

**Do not add anyone to the group `odial`.** It has no members on purpose: all programs of that account would get the access too.

To update, build again, repeat the commands above and reboot, so that every account gets the new version. If only the program changed and you are the only one logged in, installing it and running `systemctl --user restart odial` is enough.

### Accounts

- odial starts when an account logs in to its desktop. An account that does not want that runs `systemctl --user mask --now odial`, and can still start `odial` by hand like any other program.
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

1. Hold a finger on the icon in the top right corner for a second. The dial lights up.
2. Slide along the ring to pick a function: Scroll, Volume or Brightness. Start with your finger inside the dial: touches that start outside move the pointer as usual.
3. Press the centre to open it, then turn. Press the centre again to go back.

Hold the corner icon again to switch the dial off. It also switches off after two minutes without a touch.

## Configure

Every account has its own file, `~/.config/odial/config.toml`. Start from a copy of the defaults; the file explains every setting:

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

Check the file and apply it:

```sh
odial --check && systemctl --user restart odial
```

## On-screen dial

odial has no display of its own yet. It sends the messages that `dialpad_ui.py` from [asus-dialpad-driver](https://github.com/asus-linux-drivers/asus-dialpad-driver) understands, so you can run that program beside it. It uses one fixed socket for the whole computer, so only one account at a time can have it.

Stop the Python driver (`dialpad.py`) before you start `dialpad_ui.py`: when it exits, it removes the socket that `dialpad_ui.py` listens on, and the dial no longer appears on the screen until you restart `dialpad_ui.py`.

## If something is wrong

- `journalctl --user -u odial` shows what odial is doing. For more detail, run `ODIAL_LOG=odial=debug odial` in a terminal after stopping the service. The installed odial never logs touches, because any program could read them that way.
- **"may not open /dev/input/…" or "cannot create a virtual device":** you started a copy of the program instead of the installed one, the installed file lost its group, or the udev rules are missing or not active yet. `ls -l /usr/local/bin/odial` must start with `-rwxr-sr-x` and show `root odial`. Repeat the `sudo` commands above and reboot.
- **The touchpad stays off:** odial switches it off in KDE while you use the dial. Starting odial again switches it back on. You can also do it in System Settings → Mouse & Touchpad.

## Remove

```sh
systemctl --user stop odial
sudo systemctl --global disable odial
sudo rm /usr/local/bin/odial /etc/systemd/user/odial.service
sudo rm /etc/udev/rules.d/70-odial.rules /etc/modules-load.d/odial.conf
sudo groupdel odial
```

Then reboot. That gives the devices their usual owners back and ends the odial of other accounts that are still logged in. Your configuration stays in `~/.config/odial`; odial's own state is in `~/.local/state/odial`.

## Development

[AGENTS.md](AGENTS.md) describes the workflow and the checks.

## Credits and license

odial is a Rust port of [asus-dialpad-driver](https://github.com/asus-linux-drivers/asus-dialpad-driver) by its contributors, who worked out the hardware protocol and the touchpad layouts. Like the original, it is licensed under the [GNU General Public License version 2](LICENSE).
