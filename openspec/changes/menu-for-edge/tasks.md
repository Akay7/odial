# Tasks

## 1. Menu

- [x] 1.1 Check the shortcuts of Edge in the list by Microsoft ("Keyboard shortcuts in Microsoft Edge"): Ctrl + PgDn and PgUp switch the tab, Ctrl with plus and minus zooms
- [x] 1.2 Write failing tests in `settings/tests/layouts.rs` for the classes of Edge on Linux, from Flathub, and on Windows, and for its websites; and in `settings/tests/start_menu.rs` for its entry in the Start menu. Then add the classes to `layouts`; they pass on both systems
- [x] 1.3 Add Edge to the list in the README, and the change to docs/features.md
- [x] 1.4 On the PX13 with Windows, with the owner: add Edge in the settings; its menu applies in Edge *(on 26 December. The file has the entry `=msedge` with the ready-made menu. After the settings were closed, the log has all four functions of that menu, turned in both directions, with the right shortcuts)*
- [ ] 1.5 On the PX13 with Windows, with the owner: in Edge, each function does what it says *(not confirmed, because the log only has what odial sent; moved to docs/windows-trials.md)*

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems
- [x] 2.2 Independent review done and findings resolved
