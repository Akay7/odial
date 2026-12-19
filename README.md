# odial

An open DialPad driver for ASUS laptops on Linux.

Some ASUS touchpads have a dial printed in the corner. odial makes it work: turn it to scroll or to change the volume or brightness, or give it other functions for each application.

## Supported hardware and desktop

- **Laptops:** ProArt PX13 and P16 with touchpad `2808:0220`, `2808:0234`, `2808:0357`, `093A:3013` or `093A:3014`. Development happens on the PX13 HN7306EAC (`2808:0357`); the others use the layout that the Python driver lists for them and have not been tried with odial. Any other ASUS touchpad needs a `[layout]` section and its own udev rule.
- **Desktop:** KDE Plasma 6 on Wayland. Elsewhere the dial turns, but the pointer moves along with it and there are no functions per application.

This is an early version. See [docs/features.md](docs/features.md) for what is planned.

## Install

You need Rust 1.89 or newer. If you use `asus-dialpad-driver`, stop it and disable its services first: both drivers would react to every touch.

```sh
cargo build --release
install -Dm755 target/release/odial ~/.local/bin/odial
install -Dm644 dist/odial.service ~/.config/systemd/user/odial.service

# Access to the touchpad, its light and the virtual input device
sudo install -Dm644 dist/70-odial.rules /etc/udev/rules.d/70-odial.rules
sudo udevadm control --reload
sudo modprobe uinput
sudo udevadm trigger --settle --subsystem-match=input --subsystem-match=hidraw --subsystem-match=misc

systemctl --user daemon-reload
systemctl --user enable --now odial
```

**What the udev rules allow.** Every program you run, not only odial, can then:

- read all touches on the touchpad and send commands to its hardware;
- create virtual input devices, and so type and click in any window, which Wayland otherwise prevents. KDE Connect and Steam install the same rule.

The rules do not let programs read your keyboard.

## Use

1. Hold a finger on the icon in the top right corner for a second. The dial lights up.
2. Slide along the ring to pick a function: Scroll, Volume or Brightness. Start with your finger inside the dial: touches that start outside move the pointer as usual.
3. Press the centre to open it, then turn. Press the centre again to go back.

Hold the corner icon again to switch the dial off. It also switches off after two minutes without a touch.

## Configure

Start from a copy of the defaults; the file explains every setting:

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
~/.local/bin/odial --check && systemctl --user restart odial
```

## On-screen dial

odial has no display of its own yet. It sends the messages that `dialpad_ui.py` from [asus-dialpad-driver](https://github.com/asus-linux-drivers/asus-dialpad-driver) understands, so you can run that program beside it.

Stop the Python driver (`dialpad.py`) before you start `dialpad_ui.py`: when it exits, it removes the socket that `dialpad_ui.py` listens on, and the dial no longer appears on the screen until you restart `dialpad_ui.py`.

## If something is wrong

- `journalctl --user -u odial` shows what odial is doing. For more detail, run `ODIAL_LOG=odial=debug ~/.local/bin/odial` in a terminal after stopping the service. `trace` instead of `debug` also shows every touch.
- **"cannot read /dev/input/…" or "cannot create a virtual device":** the udev rules are missing or not active yet. Repeat the four `sudo` commands above or reboot, then run `systemctl --user restart odial`.
- **The touchpad stays off:** odial switches it off in KDE while you use the dial. Starting odial again switches it back on. You can also do it in System Settings → Mouse & Touchpad.

## Remove

```sh
systemctl --user disable --now odial
rm ~/.local/bin/odial ~/.config/systemd/user/odial.service
systemctl --user daemon-reload
sudo rm /etc/udev/rules.d/70-odial.rules
sudo udevadm control --reload
```

The device access ends with the next reboot. Your configuration stays in `~/.config/odial`; odial's own state is in `~/.local/state/odial`.

## Development

[AGENTS.md](AGENTS.md) describes the workflow and the checks.

## Credits and license

odial is a Rust port of [asus-dialpad-driver](https://github.com/asus-linux-drivers/asus-dialpad-driver) by its contributors, who worked out the hardware protocol and the touchpad layouts. Like the original, it is licensed under the [GNU General Public License version 2](LICENSE).
