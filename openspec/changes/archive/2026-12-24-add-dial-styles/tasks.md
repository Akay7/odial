# Tasks

Implement after `set-up-dial-on-screen`.

## 1. Styles

- [x] 1.1 Write a test that keeps today's picture, then draw it from a set of values
- [x] 1.2 Write failing tests for `style` in the configuration, and add it
- [x] 1.3 Write failing tests for every style: selection, value and pressed centre can be told apart, and the contrast of the text
- [x] 1.4 Add dusk, light and minimal
- [x] 1.5 Move reading the colour scheme to the library, and add the style with KDE colours
- [x] 1.6 Write failing tests for another size: the place, the edges and the clickable circle; add compact
- [x] 1.7 Write failing tests for a reload with another style, and apply it to a dial on the screen
- [x] 1.8 Check the memory and the time for painting with every style

## 2. Choosing

- [x] 2.1 Write failing tests for the choice in the settings window, and add it
- [x] 2.2 Add a system test: another style while the dial is on the screen; see it fail with broken code

## 3. Showing it

- [x] 3.1 Update the default configuration, the README and docs/features.md
- [x] 3.3 Make the size a setting of its own
- [x] 3.2 Show the owner pictures of all styles, and change what they do not like

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` and `tests/vm/run.sh` pass
- [x] 4.2 Independent review done and findings resolved
