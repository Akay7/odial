# Tasks

Each group begins with tests that fail.

## 1. What is not known yet

- [x] 1.1 In the virtual machine: KWin takes a device with absolute axes for a mouse, also with two screens, and the place is right on each
- [x] 1.2 In the virtual machine: KWin keeps acceleration off for the device of odial when that is created again

## 2. Configuration

- [x] 2.1 Tests in `tests/config.rs` for each scenario of `configuration` in this change, and in `tests/versions.rs` for an unknown `aim` and an unknown setting in `wheel`. `tests/configs/current.toml` has the setting
- [x] 2.2 `Wheel` in `src/config.rs`, and its words in `src/skip.rs`

## 3. The dial

- [x] 3.1 Tests in `tests/dial.rs` for each scenario of `radial-menu` that needs no device, and for: sliding from the centre to the ring, a lift just before and after the deadline, a reload, and hiding
- [x] 3.2 `Effect::Wheel` in `src/dial.rs`, without I/O
- [x] 3.3 Tests in `tests/daemon.rs`: the button is released when the user leaves, the window changes and odial stops. Then `src/daemon.rs`

## 4. Holding and pointing

- [x] 4.1 Tests for the steps of the mouse and the place of the cursor: every direction, several turns, two screens, a window at the edge
- [x] 4.2 The second device and the button that stays down in `src/linux/{devices,output}.rs`. The installed program opens `/dev/uinput` once for each device before it gives its group up
- [x] 4.3 The gamepad: tests for the order of button and stick at the lift and at the next touch, and for when it is there. Then a third device in `src/linux/{devices,output}.rs`
- [x] 4.4 Tests in `tests/kde.rs`: the place of the window, only while it is needed, and acceleration. Then the KWin script and `src/linux/{kde,desktop}.rs`
- [x] 4.5 Windows: the note in the log, with a test

## 5. Settings window

- [x] 5.1 Tests in `settings/tests/document.rs`: reading, writing, changing and removing a wheel, with comments and unknown settings. Then `settings/src/document.rs`
- [x] 5.2 Tests in `settings/tests/window.rs` for recording one key, Alt alone, two keys, the list of buttons, and what the page says if something is missing. Then the third choice on the page for a function, and the button in the list
- [x] 5.3 The pages in the looks of both systems, drawn with `cargo run -p odial-settings --example pages`, and looked at
- [x] 5.4 "Radial menu" as the first entry of the list for adding a function, after the first trial: tests in `settings/tests/window.rs`, then the entry and the README

- [x] 5.5 The name "radial menu" instead of "weapon wheel" in everything that people read, and where apps differ from games
- [x] 5.6 `back` for the mouse: tests for the configuration, the movement, the document, the page and in the virtual machine, then the setting, the movement and the switch

## 6. System test and documentation

- [x] 6.1 Tests in `tests/vm/inside/tests.py`: the cursor after several turns at different speeds, the same with the mouse, the left bumper with the right stick, a wheel set up in the settings window and tried before saving, and the button after odial is killed. See them fail with broken code (except the one that kills odial: there the kernel removes the devices, so no mistake in odial makes it fail)
- [x] 6.2 README with an example and the note about multiplayer games, and the row in docs/features.md
- [x] 6.3 Remove `examples/weapon_wheel.rs`

## 7. Checks and review

- [x] 7.1 `cargo fmt --check`, clippy for both systems, `cargo test --workspace` and `tests/vm/run.sh` pass
- [x] 7.2 On the PX13 with the owner: setting the wheel up in the settings window, and using it in games with Tab, the middle button and the left bumper, a pie menu in Blender with the mouse, and the dial in other apps as before
- [x] 7.3 Independent review done and findings resolved
