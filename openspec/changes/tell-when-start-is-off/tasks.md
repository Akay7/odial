# Tasks

## 1. Window

- [x] 1.1 Write failing tests in `tests/start_at_sign_in.rs` for telling a start that is switched off for all from one that nobody has set up. Then add it to `src/windows/autostart.rs`
- [x] 1.2 Write failing tests in `settings/tests/window.rs` for the message at the bottom, what comes before it, the page of the dial with both kinds of "off", and starting odial by switching it on; and one in `settings/tests/windows_service.rs` for what the window learns. Then change `settings/src/window.rs` and `settings/src/windows/service.rs`
- [x] 1.3 Add pages to the example `pages`, and look at them in the looks of both systems, also at the smallest width
- [x] 1.4 The README and docs/features.md
- [x] 1.5 Write a failing test in `settings/tests/window.rs` for the button that opens Startup Apps, then add it and use this name everywhere
- [x] 1.6 Change the test for the text below the switch, so that it also says what Startup Apps shows then, see it fail, and change the text and the README

## 2. Checks and review

- [ ] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh`
- [ ] 2.2 On the PX13 with Windows, with the owner: switch the start off in the window, and then under Startup Apps; each time the window says so. The button opens Startup Apps, and odial starts when the switch of the window goes on
- [x] 2.3 Independent review done and findings resolved
