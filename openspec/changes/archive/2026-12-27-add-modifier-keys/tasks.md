# Tasks

Each group begins with tests that fail.

## 1. Configuration

- [x] 1.1 Tests in `tests/config.rs`: `modifier` with its three words, in a group, refused at a group, without rotation, twice in one menu and its groups, accepted in two menus; no built-in function has one; `quick` of an application with and without the key
- [x] 1.2 Tests in `tests/versions.rs`: an unknown word is skipped and named, and the function stays. `tests/configs/current.toml` has the setting, the files of earlier versions stay as they are
- [x] 1.3 `Modifier`, `Function::modifier` and `Profile::quick` in `src/config.rs`, and the word in `src/skip.rs`

## 2. The dial

- [x] 2.1 Tests in `tests/dial.rs` for each scenario of `dial-gestures` in this change, and for: hiding while the key is held, another profile while the key is in use, another finger, switching off, holding the centre
- [x] 2.2 The held key in `src/dial.rs`, without I/O
- [x] 2.3 Tests in `tests/display.rs`: a function for a key is shown like an open one, also from the default profile, with its value; then the menu again. Then `src/display.rs`

## 3. Held keys

- [x] 3.1 Tests for what both systems share: exactly one key, and a change that has to last
- [x] 3.2 Tests in `tests/daemon.rs`: the keys are asked for before touches, not at all without a function for them, again after a reload, and a release without a touch brings the menu back. Then `src/daemon.rs`
- [x] 3.3 Linux: `src/linux/modifiers.rs`, with a test against a small Wayland server of its own (version 5, version 1, no such protocol, server gone and back). Add the crates, and check `packaging` for licences and requirements
- [x] 3.4 Windows: `src/windows/modifiers.rs`, with tests that press no keys
- [x] 3.5 `Output` on Windows leaves out keys that are held, tested with the events that it would send

## 4. Settings window

- [x] 4.1 Tests in `settings/tests/document.rs` for each scenario of `settings-window` in this change, and in `settings/tests/window.rs` for the row, the list and the refusal
- [x] 4.2 The row in the dialog, the key in the list, and `Document`, in the looks of both systems. Look at the pages that `cargo run -p odial-settings --example pages` draws

## 5. Documentation and the virtual machine

- [x] 5.1 README, `config/default.toml` and `config/default-windows.toml` (as a comment), and docs/features.md: row 47, and the line about modifier keys under "Later" goes
- [x] 5.2 A test in `tests/vm/inside/tests.py`: with a simulated keyboard, Shift and turning use the function for Shift, and letting go brings the menu back

## 6. Checks and review

- [x] 6.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on Windows, and clippy for Linux
- [x] 6.2 The same on Linux, and `tests/vm/run.sh`
- [ ] 6.3 On the PX13 with Windows, with the owner: Shift and turning from the menu, from an open function and with the dial closed; Ctrl with undo; the volume with Ctrl and with Alt; Shift five times with scrolling or brightness in between, and the right Shift for ten seconds, to see whether Windows offers Sticky Keys or Filter Keys (then the README has to say so); typing capital letters shows nothing *(partly done: the owner tried all of it apart from Sticky Keys and Filter Keys, and it was good. Those are moved to docs/windows-trials.md, because their shortcuts are switched off on this laptop)*
- [x] 6.4 Independent review done and findings resolved

## 7. Findings of the review

- [x] 7.1 The tests of the Linux client also run with the libraries that the installed odial has, in `%check` of `packaging/odial.spec`. Together with the settings window, they only tried libwayland
- [x] 7.2 An own key does not count if odial reads its press and release late: a test in `tests/modifiers.rs`, then `Steady::report`
- [x] 7.3 A test that a key in any menu is enough for odial to ask for keys
- [x] 7.4 The log names the socket and KDE Plasma 6.6 if there is no connection, and the settings window names Plasma 6.6 on Linux
