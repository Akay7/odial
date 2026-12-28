# Tasks

## 1. Media keys

- [x] 1.1 Tests in `tests/shortcuts.rs` with a Plasma that is only pretended: each scenario of this change, each held key, the order of fast steps, no answer, a failed action, several keys, and nothing asked without a held key. See them fail
- [x] 1.2 `src/linux/shortcuts.rs`, and `Output` uses it
- [x] 1.3 The same call for both systems in `main`
- [x] 1.4 A test in `tests/vm/inside/tests.py` with an action in KWin for Volume Up: holding Ctrl and turning carries it out. See it fail with the old code
- [x] 1.5 README, `config/default.toml` and docs/features.md

## 2. Checks and review

- [x] 2.1 `cargo fmt --check`, clippy for both systems, `cargo test --workspace` and `tests/vm/run.sh` pass
- [x] 2.2 Independent review done and findings resolved: steps that waited too long, also on a screen with another user, and shortcuts of programs that do not run
- [x] 2.3 On the PX13 with the owner: Ctrl and the volume
