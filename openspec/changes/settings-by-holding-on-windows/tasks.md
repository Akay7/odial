# Tasks

## 1. To the front

- [x] 1.1 Try on the PX13 that Windows refuses a program in the background, and allows it after an empty mouse event which does not move the pointer
- [x] 1.2 Write failing tests for raising: no event if Windows allows it at once, one after a refusal, and a report if it refuses again. Then implement it in `windows::settings` and `windows::output`

## 2. Hidden settings

- [x] 2.1 Write failing tests in `tests/window.rs` and `tests/settings_window.rs`: minimised and shown again, two windows, started later, and no search if only a title changes. Then implement it in `windows::{settings, window, events}`

## 3. The current app

- [x] 3.1 Write tests in `settings/tests/start_menu.rs` for what is saved for a program and for an app of the Store, for the desktop, and for recognising an installed program by its window
- [x] 3.2 Bring the README and docs/features.md up to date

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems
- [ ] 4.2 On the PX13 with Windows, with the owner: hold the centre while the settings are closed, behind another window, and minimised; the dial leaves the screen while they are minimised; add the app in use (not confirmed; moved to docs/windows-trials.md. The log of the owner's use on 26 December has three holds that asked for the settings, and the settings have logged no refusal by Windows. But it does not say where the window was before and after)
- [x] 4.3 Independent review done and findings resolved
