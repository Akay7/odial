# Tasks

## 1. Values

- [x] 1.1 Write failing tests in `tests/value.rs` and `tests/commands.rs` for the two commands that odial answers itself, and for others that only look like them; add `Quantity::asked_by` and use it in `output::read`
- [x] 1.2 Write a failing test in `tests/display.rs` for a value that comes at once and is read again for a moment; change `display`
- [ ] 1.3 On the PX13 with Windows, with the owner: volume and brightness follow the finger, and the last number is that of Windows *(the volume follows: 230 numbers, 13 ms on average. One took 374 ms, because Windows did not answer earlier. Open: the brightness)*

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on GitHub
- [ ] 2.2 Independent review done and findings resolved
