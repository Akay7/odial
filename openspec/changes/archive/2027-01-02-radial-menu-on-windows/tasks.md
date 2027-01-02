# Tasks

Each group begins with tests that fail.

## 1. What both systems share

- [x] 1.1 `tests/wheel_steps.rs` for both systems: every direction, the steps of the mouse to each side, and that it stays where it has arrived. It fails because `odial::wheel` is missing
- [x] 1.2 `src/wheel.rs` with direction, steps, times and the loop that moves the mouse, taken from `src/linux/wheel.rs`, which uses it. `tests/wheel.rs` is unchanged except for what has moved; here, clippy for Linux shows that it compiles

## 2. Holding and pointing on Windows

- [x] 2.1 `tests/windows_wheel.rs` with a desk of its own, for the scenarios of `radial-menu`: holding a key and each mouse button, the cursor around the window, on the second screen, at the edge and with a scale, the mouse with a visible and a hidden cursor, several turns, going back, and a touch right after that. Each fails because `odial::windows::wheel` is missing
- [x] 2.2 `src/windows/wheel.rs`, and in `src/windows/keys.rs` what holds a button and what moves the mouse. The tests of 2.1 pass
- [x] 2.3 A test that asks the real Windows for the place of the window, the cursor and the scale, and changes nothing

## 3. Letting go

- [x] 3.1 Tests: a release that Windows refuses, a program of an administrator in front, a new touch meanwhile, a button that is down at the start, and one that is up
- [x] 3.2 Trying again in `src/windows/wheel.rs`. The tests pass, and fail without it

## 4. Joining it with odial

- [x] 4.1 Tests in `tests/windows_output.rs`: `grip` reaches the desk, `offer` names a wheel that does nothing once with the reason, and not one with Tab, and only the first configuration releases what is down. They fail because all are named and nothing is sent
- [x] 4.2 `src/windows/output.rs`. The tests pass

## 5. Settings window

- [x] 5.1 The tests of the radial menu in `settings/tests/window.rs` run on both systems, and new ones check what Windows says about a controller and which buttons of the mouse it lists. They fail on Windows because the choice is missing there
- [x] 5.2 `settings/src/window.rs` and the words of both systems. The tests pass
- [x] 5.3 The pages drawn with `cargo run -p odial-settings --example pages`, and looked at

## 6. Controller

- [x] 6.1 `tests/windows_gamepad.rs` with a bus of its own: the version, the first free number, the bytes of each button, trigger and stick, a driver that refuses, one without the wait, and the end. They fail because `odial::windows::gamepad` is missing
- [x] 6.2 `src/windows/gamepad.rs`. The tests pass
- [x] 6.3 Tests in `tests/windows_wheel.rs` and `tests/windows_output.rs`: order of button and stick at the lift and at the next touch, a key with a stick, no driver, a controller that is not there yet, a reload without one, and the user leaving. They fail because such a wheel is ignored
- [x] 6.4 The controller in `src/windows/{wheel,output}.rs`. The tests pass

## 7. Documentation

- [x] 7.1 README, `config/default-windows.toml`, and the rows in docs/features.md say what works on Windows and what needs the driver. `tests/config.rs` still accepts the examples

## 8. Checks and review

- [x] 8.1 `cargo fmt --check`, clippy for both systems and `cargo test --workspace` pass
- [x] 8.2 An independent review by a subagent is done, and its result is compared with the specification

## 9. Findings of the review

- [x] 9.1 A release is only done when it is certain, also with a program in front about which Windows tells nothing, with another keyboard layout, with two names for one button, and at the end of odial
- [x] 9.2 The controller stays if the driver refuses a change, which is sent again, and it may take longer than a second to get ready
- [x] 9.3 The mouse gets to the other side within 0.2 s although Windows wakes odial up late
- [x] 9.4 A wheel closes when another program with the same functions comes to the front, on both systems
- [x] 9.5 The log names the app of each function that does nothing
- [x] 9.6 Tests with hidden windows check what the real Windows tells
- [x] 9.7 The specification, the design and the README say what the code does
- [x] 9.8 All checks pass again
