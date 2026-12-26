# Tasks

"On the laptop" means the PX13 with Windows, "on Linux" a computer or GitHub with Linux.

## 1. Trying the risky parts

- [x] 1.1 Install the Rust toolchain on the laptop, after asking the owner; a small program that uses the crate `windows` compiles and runs
- [x] 1.2 Write `examples/windows_touchpad.rs`, which reads contacts with Raw Input, switches the light and holds the pointer with a mouse hook. Run it on the laptop with and, after asking the owner, without the services of ASUS. Write the answers into design.md. Afterwards the services are as before *(tried on 26 December with the first version of the example, before it came into the repository; the answers are in design.md, and the services ran again afterwards. Its modes `light` and `hold` were not run again since then)*
- [x] 1.3 Show the owner the result. The driver of ASUS has a dial of its own; find out how it switches, and write into `follow-windows-desktop` and `install-on-windows` how odial and the installer live with it

## 2. Boundary

- [x] 2.1 Add `.gitattributes`; after a fresh checkout on Windows, `git status` is clean and `git ls-files --eol` shows no CRLF in the working tree
- [x] 2.2 Write a failing test that compares a table of keys with `evdev`, then add `config::Key` and use it in `config`, `output` and the settings window; the existing tests of the configuration and of the keys pass
- [x] 2.3 Write failing tests for the rules of the preview without a bus, then separate them from the connection; the tests with D-Bus still pass
- [x] 2.4 Move the Linux parts of `odial` to `linux`, and let `main` only use `platform`; all checks and `tests/vm/run.sh` pass on Linux
- [x] 2.5 Do the same for `odial-display` and `odial-settings`; all checks and `tests/vm/run.sh` pass on Linux

## 3. Compiling on Windows

- [x] 3.1 Write failing tests for the folders on Windows, then add `files` and the stand-ins; `odial --check` accepts `config/default.toml` on Windows
- [x] 3.2 Write a failing test for the helper with the message loop (a message arrives, the thread ends with its handle), then add `windows::messages`; the test passes on Windows
- [x] 3.3 Let `odial-display` and `odial-settings` compile on Windows, where they end with a message that they do not work there yet; `cargo test --workspace` passes on Windows
- [ ] 3.4 Add the Windows job to `ci.yml`, with format, clippy and tests; it passes on GitHub *(not done here: the job needs a permission to push it, and belongs to task 5.1 of `install-on-windows` now)*
- [x] 3.5 Describe the boundary and the checks on Windows in AGENTS.md, and add the seven stages to docs/features.md

## 4. Checks and review

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on Linux
- [x] 4.2 Independent review by a subagent done and findings resolved
