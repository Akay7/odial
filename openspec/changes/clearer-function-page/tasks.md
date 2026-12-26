# Tasks

## 1. Page

- [x] 1.1 Write failing tests in `settings/tests/window.rs`: the names of the buttons for an existing and a new function and group, the sentence below them, the message when something else is chosen first, and round choices for the keys. Then change `settings/src/window.rs`
- [x] 1.2 Look at the pages that `cargo run -p odial-settings --example pages` draws, in the looks of both systems
- [x] 1.3 Add the change to docs/features.md

## 2. Checks and review

- [ ] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh`
- [ ] 2.2 On the PX13 with Windows, with the owner: it is clear what each button does
- [ ] 2.3 Independent review done and findings resolved
