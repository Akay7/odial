# Tasks

## 1. Virtual device

- [x] 1.1 Try that one open `/dev/uinput` can create a second device after the first is destroyed (in the virtual machine of `test-in-virtual-machine`)
- [x] 1.2 Write failing tests for when a new configuration needs another device
- [x] 1.3 Create the device from a file that stays open, and replace it only if a key is missing

## 2. Reloading odial

- [x] 2.1 Write failing tests for `Dial` with new settings and a new layout, while it is off, open and touched
- [x] 2.2 Let `Dial` take new settings and a new layout
- [x] 2.3 Write failing tests for `operate`: changed and unchanged menu, and a reload while another user is at the screen
- [x] 2.4 Let `operate` take new configurations
- [x] 2.5 Write a failing test for a changed `menu_slices` in the display feed, and implement it
- [x] 2.6 Write failing tests for loading again: a mistake, a removed file, a missing layout, and a layout for a known touchpad
- [x] 2.7 Read the configuration again on `SIGUSR1`, and keep the old one if the new one cannot be used

## 3. Display, settings window and services

- [x] 3.1 Write failing tests for the display: a new position, a dragged dial and a mistake in the file
- [x] 3.2 Read the position again on `SIGUSR1`
- [x] 3.3 Write a failing test that both service files support reloading, and add `ExecReload`
- [x] 3.4 Write a failing test for the command that the settings window runs after saving, and reload instead of restarting
- [x] 3.5 Update the README, the comment in `odial-display.service` and docs/features.md

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass
- [x] 4.2 Try it in the virtual machine: save in the settings window with the dial on, add a new key, reload a file with a mistake
- [x] 4.3 Independent review done and findings resolved
