# Tasks

## 1. Values

- [x] 1.1 Write failing tests in `tests/value.rs` and `tests/commands.rs` for the two commands that odial answers itself, and for others that only look like them; add `Quantity::asked_by` and use it in `output::read`
- [x] 1.2 Write a failing test in `tests/display.rs` for a value that comes at once and is read again for a moment; change `display`
- [x] 1.4 Write failing tests in `tests/windows_brightness.rs` for the value that was set last, before the screen has it and until somebody else may have changed it; show it on the dial
- [x] 1.3 On the PX13 with Windows, with the owner: the volume follows the finger, and the last number is that of Windows *(from the logs of two trials: 230 numbers after 13 ms on average, and with the finished version 193 after 15 ms. Two of them took 360 ms, both at the first turn after a pause, because Windows did not answer earlier. The numbers are read from Windows. The brightness jumped, which 1.4 mends)*
- [ ] 1.5 On the PX13 with Windows, with the owner: the brightness follows the finger without jumping back, and the last number is that of Windows *(not tried since 1.4; moved to docs/windows-trials.md)*

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on GitHub
- [x] 2.2 Independent review done and findings resolved
