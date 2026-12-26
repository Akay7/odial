# Tasks

## 1. The lock picture

- [x] 1.1 Write failing tests in `tests/presence.rs`: the lock picture in front keeps odial away, also in other case; another program with that name, no window in front and an ordinary program do not; a known lock is named first. Then add the path to `Facts` and the rule to `why_away`; they pass
- [x] 1.2 Write a failing test that a new window in front is news, then follow it in `session::follow`; it passes
- [x] 1.3 Measure how long `facts` takes before and after; it stays below a tenth of a millisecond more *(on the PX13, 3000 times: 0.16 ms instead of 0.11 ms in the middle)*
- [x] 1.4 README, docs/features.md, and a line in docs/windows-trials.md
- [x] 1.5 After the review: a test that `facts` has the program in front, seen failing without it

## 2. Checks and review

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems *(GitHub run 51976001255, with the system tests and the check of the installer)*
- [x] 2.2 Independent review done and findings resolved
