# Tasks

Each group begins with tests that fail.

## 1. Messages

- [x] 1.1 Tests in `tests/display.rs` for each scenario of `display-feed` in this change, and for a message that is too long. Then `src/display.rs`, and `Modifier::label` in `src/config.rs`
- [x] 1.2 Tests in `tests/daemon.rs`: whether the desktop tells the keys is passed on before the first menu, and again when it changes. Then `HeldKeys`, `Machine` and `daemon::operate`
- [x] 1.3 Tests in `tests/keystate.rs` and `tests/windows_modifiers.rs` for whether keys are told: KWin with version 5, an older one, none, and after the connection has ended. The ones for KWin ran on GitHub, see 5.2

## 2. The dial on the screen

- [x] 2.1 Tests for `display/src/message.rs`: with and without the new parts, and with ones that make no sense
- [x] 2.2 Tests of the pictures for each scenario of `on-screen-dial` in this change, in all styles and both sizes: nothing outside the centre changes, the contrast, long titles, and no keys gives the same picture as before. Then `display/src/picture.rs`
- [x] 2.3 Look at the pictures of all styles and both sizes, and let the example `pictures` draw them
- [x] 2.4 After trying it, the owner did not want the held key on the dial: tests in `tests/display.rs` and `display/tests/message.rs` that an open function names none, one in `display/tests/keys.rs` that its title and value are in the middle together, and the pictures of `classic` and the sums in `display/src/picture.rs` from before there were keys. Then take it out of the message and the picture

## 3. Settings window

- [x] 3.1 Tests in `settings/tests` for each scenario of `settings-window` in this change, on both systems. Then the hint and the tip, and a look at the pages that the example `pages` draws

## 4. Documentation

- [x] 4.1 README: "Turning with a key held" and "On-screen dial". docs/features.md: row 48

## 5. Checks and review

- [x] 5.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on Windows, and clippy for Linux
- [x] 5.2 The same on Linux, and `tests/vm/run.sh` *(GitHub run 51977191010, with 2.4)*
- [ ] 5.3 On the PX13 with Windows, with the owner: the two pictures on the dial, and the texts in the settings
- [x] 5.4 Independent review done and findings resolved, and another one for 2.4
