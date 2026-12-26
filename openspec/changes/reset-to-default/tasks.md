# Tasks

## 1. Defaults

- [x] 1.1 Write failing tests in `settings/tests/document.rs` for the default of each kind of menu and function, and for what the file has after a reset: comments elsewhere, the other apps, `show`, `name` and `match` stay. Then add them to `document` and `layouts`
- [x] 1.2 Write failing tests in `settings/tests/window.rs` for both buttons: where they are and are not, when they can be clicked, saving, cancelling, and a reset of what the page does not show. Then add them to `window`

## 2. Documentation

- [x] 2.1 The README, docs/features.md, and pages with the buttons in the example `pages`; look at them in the looks of both systems

## 3. Checks and review

- [ ] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh`
- [ ] 3.2 On the PX13 with Windows, with the owner: reset a function and a menu
- [ ] 3.3 Independent review done and findings resolved
