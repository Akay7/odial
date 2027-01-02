# Proposal

## Why

On Windows, the window under the pointer scrolls while a finger turns odial's dial, and holding the centre also opens a round menu with Volume, Scroll and Undo. Both come from Windows: the touchpad driver of ASUS reports its dial as one like the Surface Dial, and Windows reacts to those by itself. So each touch does two things at once.

## What Changes

- While odial's dial is on, odial takes what Windows gets from that dial, so Windows does nothing with it, also where a touch begins just beside the ring.
- It gives it back when the dial goes off, when odial pauses and when it ends. Nothing in the settings of Windows or ASUS changes, and no administrator is needed.
- **A real Surface Dial probably does nothing meanwhile**, because odial asks for all such dials. That has not been tried, for lack of one. Swiping odial's dial off brings it back.
- This only happens while the driver of ASUS switches the dial. Without that driver, Windows gets no such dial.

Different from the Python driver on purpose: that one is only for Linux, where the desktop does not react to the dial.

## Capabilities

### Modified Capabilities

- `asus-dial`: what odial does about the dial that the driver reports to Windows.

## Impact

A new `src/windows/radial.rs`, which `src/windows/desktop.rs` starts, `src/windows/com.rs`, more features of the crate `windows`, the README, docs/features.md and docs/windows-trials.md. `src/main.rs` tells the desktop whether the dial is on, which does nothing on Linux. No new crates or rights.
