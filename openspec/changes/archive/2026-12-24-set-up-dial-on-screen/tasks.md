# Tasks

## 1. Switching the picture off

- [x] 1.1 Write failing tests for `show` in the configuration, and add it
- [x] 1.2 Write failing tests for the display with `show` off, and for a reload that changes it
- [x] 1.3 Show nothing while it is off

## 2. The page in the settings window

- [x] 2.1 Write failing tests for reading and changing `hide_after` and `show` in the file, with comments and other settings kept
- [x] 2.2 Write failing tests for the page: the defaults, no number, and switching the time off and on
- [x] 2.3 Add the page
- [x] 2.4 Write failing tests for tabs and for saving at once, also with unsaved menus and a file that cannot be written; add both

## 3. Trying it

- [x] 3.1 Add system tests: the picture off and on again, and a dial that stays; see them fail with broken code
- [x] 3.2 Update the default configuration, the README and docs/features.md

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` and `tests/vm/run.sh` pass
- [x] 4.2 Independent review done and findings resolved
