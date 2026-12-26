# Tasks

## 1. The lock picture

- [ ] 1.1 Write failing tests in `tests/presence.rs`: the lock picture in front keeps odial away, also in other case; another program with that name, no window in front and an ordinary program do not; a known lock is named first. Then add the path to `Facts` and the rule to `why_away`; they pass
- [ ] 1.2 Write a failing test that a new window in front is news, then follow it in `session::follow`; it passes
- [ ] 1.3 Measure how long `facts` takes before and after; it stays below a tenth of a millisecond more
- [ ] 1.4 README, docs/features.md, and a line in docs/windows-trials.md

## 2. Checks and review

- [ ] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems
- [ ] 2.2 Independent review done and findings resolved
