# Tasks

## 1. Window

- [x] 1.1 Write a failing test that starts the program on a desktop that nobody sees, asks its hidden windows to close, and then closes it by its cross, while it is open, while it is minimised, and while it opens. Then let the hidden window ignore that
- [x] 1.2 Note in the design of `install-on-windows` what `taskkill` does, and add the row in docs/features.md

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and the job `windows-installer`
- [x] 2.2 On the PX13 with Windows, with the owner: run Setup with an unsaved change, cancel both, and use the window; then run Setup again without a change
- [x] 2.3 Independent review done and findings resolved
