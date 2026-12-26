# Tasks

This change can only be archived after `follow-windows-desktop`, which adds the spec `asus-dial`.

## 1. Swipe

- [x] 1.1 Write failing tests in `tests/dial.rs` and `tests/daemon.rs`: holding the icon does nothing, the swipe opens the dial, a second finger after it changes nothing, a dial that is already on stays closed at the start and after a pause; change `dial` and `daemon`
- [x] 1.2 Write failing tests for the default of `idle_timeout` and for files with `activation_time` and `swipe`; change `config` and both default configurations
- [x] 1.3 Change the system test: the dial is on the screen after the swipe; `tests/vm/run.sh` passes on GitHub
- [x] 1.4 Update the README and docs/features.md
- [ ] 1.5 On the PX13 with Windows, with the owner: the dial appears with the swipe, and not after unlocking the screen

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems
- [x] 2.2 Independent review done and findings resolved
