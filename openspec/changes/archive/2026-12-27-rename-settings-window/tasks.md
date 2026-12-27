# Tasks

## 1. Name

- [x] 1.1 Write failing tests for the name in the entry for Linux, in the program file on Windows and in the shortcut that Setup makes, in `tests/installation.rs`, `settings/tests/version.rs` and `settings/tests/name.rs`. Then rename it there
- [x] 1.2 The texts of Setup, `test-installer.ps1`, the README, docs/releasing.md, docs/features.md and the plan `install-on-windows`

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and the job `windows-installer`
- [x] 2.2 On the PX13 with Windows, with the owner, after uninstalling the odial that has the old name: the Start menu has "odial settings" and not the old name. See whether a search for "dial" finds it
- [x] 2.3 Independent review done and findings resolved
