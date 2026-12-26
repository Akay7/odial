# Tasks

## 1. Holding the centre

- [x] 1.1 Write failing tests for the hold in `dial`, with all its ways to end and the time without further events; add the effect
- [x] 1.2 Move the code that starts the settings to the library, with its tests, and use it in `odial-display` as before
- [x] 1.3 Write failing tests for the effect in the daemon, also for a missing program and another user at the screen; carry it out without the rights of odial

## 2. Dial above a full-screen window

- [x] 2.1 Write failing tests for the active window in the messages, for a change of it, and for a desktop that does not tell it; add it
- [x] 2.2 Write failing tests for reading it in `odial-display`, and for the layer that follows from it; use it

## 3. System and documents

- [x] 3.1 Add system tests with a full-screen window: the dial is above it with the settings open behind, and holding the centre opens the settings, or raises them, with the picture on and off; see them fail with broken code
- [x] 3.2 Update the README and docs/features.md

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` and `tests/vm/run.sh` pass
- [x] 4.2 Try it in a real game
- [x] 4.3 Independent review done and findings resolved
