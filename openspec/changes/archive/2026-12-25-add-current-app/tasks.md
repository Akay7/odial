# Tasks

## 1. odial

- [x] 1.1 Write failing tests for `name` and for patterns that end with a digit; add both, with one matching function for odial and the settings window
- [x] 1.2 Write a failing test for asking odial for the window that was used last; add the method

## 2. Settings window

- [x] 2.1 Write failing tests for reading and writing `name`, for showing it, and for "Added" in the search with the new rule for numbers; add them
- [x] 2.2 Write failing tests for the window that odial tells when the settings open and after a click on the dial, also with an odial that does not have the method; add it to `link`
- [x] 2.3 Write failing tests for the offer, the question for the name and adding an installed program; add them
- [x] 2.4 Add a system test: a program that is not installed gets its own menu from the offer
- [x] 2.5 Update the README, `config/default.toml` and docs/features.md

## 3. Checks and review

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` and `tests/vm/run.sh` pass
- [x] 3.2 Try it with a real game in full screen
- [x] 3.3 Independent review done and findings resolved
