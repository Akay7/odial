# Tasks

## 1. Window

- [x] 1.1 Find out on GitHub which window is in front when `there_is_one_window_for_the_usual_file` fails, and why
- [x] 1.2 Let that test look whether the raised window stays in front, and see it fail in every run on GitHub. Write a failing test for noticing that an own window was in front, with events that are only pretended. Then let a new window raise itself only if it has not been in front
- [x] 1.3 Write a test for a new window that Windows keeps behind. It passes with the old code and with the new one, and fails if the event alone counts
- [x] 1.4 Look for other tests on Windows that can fail by chance, and correct them without testing less
- [ ] 1.5 Repeat all of these tests on GitHub at least 200 times, also on busy computers: they pass every time
- [x] 1.6 Add the row in docs/features.md

## 2. Checks and review

- [ ] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and all jobs on GitHub
- [x] 2.2 Independent review done and findings resolved
