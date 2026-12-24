# Tasks

## 1. odial

- [x] 1.1 Write failing tests for the last window and for whether the settings window is active, and offer both on the session bus
- [x] 1.2 Write failing tests for a preview: accepted, refused, ended by closing and by a crash, and with another user at the screen; add it
- [x] 1.3 Write failing tests for the menu of the dial: settings active, another window active, and back; add it

## 2. Settings window

- [x] 2.1 Write failing tests for the menu that the window opens on, also without odial; add it
- [x] 2.2 Write failing tests for what is sent when a menu is chosen, changed, saved and left without saving, and for states that odial would refuse; add it

## 3. Trying it

- [x] 3.1 Add system tests: opening from an app, choosing another one, a change before saving, and closing without saving; see them fail with broken code
- [x] 3.2 Update the README and docs/features.md

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` and `tests/vm/run.sh` pass
- [x] 4.2 Independent review done and findings resolved
