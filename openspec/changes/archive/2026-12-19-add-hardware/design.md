# Design

## Context

odial runs as the desktop user. Device permissions come with stage 7.

## Goals / Non-Goals

**Goals:** least access; everything but the last system call can be tested without devices.

**Non-Goals:** I2C access, other makers' touchpads.

## Decisions

- **Find devices through `/sys/class/input`** instead of opening every device. It needs no permissions, and tests can use a directory.
- **Open the touchpad read-only and do not grab it.** Grabbing in the middle of a touch would leave the desktop with a finger that never lifts. KDE holds the pointer instead (stage 5).
- **The virtual device also offers relative X/Y and a left button**, never used. Without them udev tags it as a keyboard only and libinput drops its scrolling.
- **`nix` for the feature report ioctl**, already in the tree through `evdev`.

- **It claims to be a virtual device, not a USB mouse.** KDE and GNOME can switch the touchpad off while an external mouse is connected, which would include ours.

## Risks / Trade-offs

- [Sending through a real virtual device cannot run in tests without typing into the desktop] → Tests cover the event sequences; the device itself is checked by hand.
