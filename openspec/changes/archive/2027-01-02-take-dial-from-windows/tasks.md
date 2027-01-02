# Tasks

- [x] 1.1 Tests in `tests/radial.rs` for `Plan`: the dial goes on and off, a touch, and one or several other windows before and while it is on. Then `Plan` in `src/windows/radial.rs`
- [x] 1.2 Tests in `tests/radial.rs` with a pretend dial: kept while the dial is on, a new one for each touch with the old one gone before, nothing without the driver of ASUS, nothing while odial may not act, again after sleeping, gone at the end, and a refusal. Then `start` and `follow`
- [x] 1.3 The real one with `RadialController`, COM for one thread, and the features of the crate `windows`
- [x] 1.4 `src/windows/desktop.rs` starts it and ends it with the pointer, and `src/main.rs` tells whether the dial is on
- [x] 1.5 README, docs/features.md and docs/windows-trials.md
- [x] 2.1 `cargo fmt --check`, clippy for both systems and `cargo test --workspace` pass
- [x] 2.2 On the PX13 with the owner: turning, holding the centre, a tap, another window in front before and during a touch, and touches beside the ring
- [x] 2.3 Independent review done and findings resolved
