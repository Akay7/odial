# Tasks

This change can only be archived after `follow-windows-desktop`, which adds the spec `asus-dial`.

## 1. Swipe

- [x] 1.1 Write failing tests in `tests/dial.rs` and `tests/daemon.rs`: holding the icon does nothing, the swipe opens the dial, a second finger after it changes nothing, a dial that is already on stays closed at the start and after a pause; change `dial` and `daemon`
- [x] 1.2 Write failing tests for the default of `idle_timeout` and for files with `activation_time` and `swipe`; change `config` and both default configurations
- [x] 1.3 Change the system test: the dial is on the screen after the swipe; `tests/vm/run.sh` passes on GitHub
- [x] 1.4 Update the README and docs/features.md
- [x] 1.5 On the PX13 with Windows, with the owner: the dial appears with the swipe (on 26 December. The logs of that afternoon have three swipes that switched it on, and each opened the dial at the same moment. Once, Windows covered the desktop for two seconds, as it does to ask for an administrator. Then the dial was on again and stayed closed)
- [ ] 1.6 On the PX13 with Windows, with the owner: it does not appear after unlocking the screen (not tried; moved to docs/windows-trials.md. `a_dial_that_is_already_on_does_not_come_to_the_screen_by_itself` tests it for every pause)

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems
- [x] 2.2 Independent review done and findings resolved
