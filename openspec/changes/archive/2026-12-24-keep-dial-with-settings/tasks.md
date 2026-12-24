# Tasks

Implement after `reload-configuration`.

## 1. Settings above the dial

- [x] 1.1 Try in the virtual machine of `test-in-virtual-machine` that a kept-above settings window covers the dial on the layer `top`, and that the dial is above it again when another window is active
- [x] 1.2 Write failing tests for window reports: the settings window is left out, also as the first window
- [x] 1.3 Leave the settings window out, and let the KWin script keep it above the others while it is active
- [x] 1.4 Put the display on the layer `top` while a settings window is open, and back on `overlay` after that

## 2. Staying on the screen

- [x] 2.1 Write failing tests for `Dial`: starting the unused times again while it is open, closed, off and touched, and with a finger on the corner icon
- [x] 2.2 Write failing tests for `operate`: times run out while the settings are open, and after they have closed
- [x] 2.3 Look at the lock when a time runs out, and start the times again if a settings window is open
- [x] 2.4 Write a failing test that the lock is held from the click until the window ends, and hand the lock to the window
- [x] 2.5 Leave the dial on the screen at a click
- [x] 2.6 Remove the number of touches from the messages, with the code and tests that only served it

## 3. Documentation

- [x] 3.1 Update the README and docs/features.md

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass
- [x] 4.2 Try it in the virtual machine: click on the dial in a program with its own menu, wait longer than `hide_after`, save a changed menu for it, close the settings
- [x] 4.3 Independent review done and findings resolved
