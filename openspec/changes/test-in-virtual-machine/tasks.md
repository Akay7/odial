# Tasks

## 1. The machine

- [x] 1.1 Build the image without `sudo`, start it, run a program from the worktree in it and return its result
- [x] 1.2 Try that odial finds a touchpad simulated with `uhid`, and that a swipe switches its light on
- [x] 1.3 Try that KWin runs in a login session on the virtual graphics card, and that QEMU takes a picture of it
- [x] 1.4 Fail with a clear message without `/dev/kvm`, `podman` or `qemu`
- [x] 1.5 Run it in two worktrees at the same time

## 2. The tests

- [x] 2.1 Run `examples/uinput_reuse.rs`, which is task 1.1 of `reload-configuration`
- [x] 2.2 Install odial with its rights, rules and services, and test switching on, turning and switching off
- [x] 2.3 Test reloading: a new key, a mistake in the file, and saving in the settings window (task 4.2 of `reload-configuration`)
- [x] 2.4 Test the dial with the settings: staying, the menu of the window before, and the order of the windows (tasks 1.1 and 4.2 of `keep-dial-with-settings`)
- [x] 2.5 Test changing to another user
- [x] 2.6 See each test fail with deliberately broken code
- [x] 2.7 Keep logs and a picture when a test fails

## 3. GitHub

- [x] 3.1 Add the job to `ci.yml`, with the image from the cache and the logs offered for download
- [x] 3.2 Add the weekly run with a new image, which is stored only if the tests pass
- [x] 3.3 See the tests pass on GitHub for a pull request, and see them fail there with broken code
- [ ] 3.4 See the weekly run pass, which GitHub only starts once it is on `main`

## 4. Documentation, checks and review

- [x] 4.1 Describe the command in AGENTS.md, and in docs/releasing.md what remains to be checked on the laptop
- [x] 4.2 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass
- [x] 4.3 Independent review done and findings resolved
