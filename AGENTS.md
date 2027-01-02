# Working on odial

odial is a userspace driver for the ASUS DialPad (a virtual dial on the touchpad), written in Rust for Linux and Windows 11, see "Two systems" below.
It is an independent rewrite, inspired by [asus-dialpad-driver](https://github.com/asus-linux-drivers/asus-dialpad-driver) (Python), and licensed under GPL-2.0-or-later. Do not copy code from there.
The first target is the ProArt PX13 (touchpad ASCF1A03 2808:0357) on KDE Plasma 6 Wayland and on Windows 11.

## OpenSpec

Specs are managed with the OpenSpec command-line tool, the global npm package `@fission-ai/openspec` (set up with 2.4.0).
Install it with `npm install -g @fission-ai/openspec`.

- The project was set up with `openspec init --tools claude --scope project`. The skills live in `.agents/skills/` and are linked from `.claude/skills/`.
- `openspec/config.yaml` holds the context and rules that OpenSpec adds when it generates artifacts. It is edited by hand; keep it in line with this file.
- `openspec new change <name>` starts a change.
- `openspec validate <name> --strict` must pass before implementing, and again after any spec edit.
- `openspec archive <name>` moves a finished change into the main specs.

## Workflow

`docs/features.md` lists the features and the stage order. Implement them one at a time, one OpenSpec change per stage. Every other change of behaviour, however small, gets its own OpenSpec change too, with the same steps:

1. Write the proposal, spec, design (when there are real decisions) and tasks, then validate them.
2. Follow TDD: write the tests, run them and see them fail, then implement.
3. Run the checks below.
4. Ask a subagent for an independent review of the stage and resolve its findings.
5. Archive the change and update the status in `docs/features.md`.

## Checks

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

A test must stay harmless when the code it checks is broken: no input that never ends, such as `/dev/zero`. Run experiments with deliberately broken code under a memory limit: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=0 <command>`.

The tests of the pictures need at least one font on the system. What `display/src/linux/overlay.rs` does is only covered by the system tests.

The same three commands must pass on Windows, where a stable Rust with the MSVC toolchain is enough. There, `cargo test` must not touch what belongs to the user: no mouse hook, no keys, no change of the brightness, no real folders. Whether the other system still compiles can be checked with a target added by `rustup target add`:

```sh
cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings
```

The other way round, `--target x86_64-pc-windows-msvc` should do the same on Linux, but was not tried. GitHub runs the checks on both systems.

A test that starts one of the programs on Windows must not reach an odial that is in use. It sets `ODIAL_PIPES`, which takes the place of `odial` at the beginning of the names of all pipes, and `APPDATA`, `LOCALAPPDATA`, `TMP` and `TEMP` to a folder of its own. Programs pass these on to those that they start. Every program gets a time limit, and ends with its test, also if that fails. On a laptop with the touchpad, a real `odial` would hold the pointer: give it a configuration that it refuses, as `Home` in `tests/program.rs` does, or take its name first.

Some tests of the settings window on Windows open it, or bring a window to the front. That would disturb whoever works at the computer, so they only run where `CI` is set, as on GitHub, or `ODIAL_TAKE_FOCUS`. After changing `only`, `front`, `link` or `window` in `settings/src/windows`, or `src/windows/settings.rs`, run them by hand, in a terminal that is in front, and do not use anything else until they have ended: Windows only lets a program raise a window if the user has just used it or what has started it. They take a few seconds:

```sh
ODIAL_TAKE_FOCUS=1 cargo test --workspace --test program --test settings_window
```

One test of the radial menus on Windows uses a real Blender, to see whether it still moves its menus at the edge of its window as odial expects. It only runs if `ODIAL_BLENDER` says where the program is. Run it after changing `src/windows/wheel.rs`, and with a new version of Blender. The one from the Microsoft Store cannot be started like that; take the ZIP file from blender.org. Its window opens behind the others for about 40 seconds, and it does not touch the mouse, the keys or the settings of the user:

```sh
ODIAL_BLENDER=C:/path/to/blender.exe cargo test --test windows_wheel real_blender
```

`cargo run -p odial-settings --example pages -- FOLDER` draws the pages of the window into files, in the looks of both systems, without opening it.

### System tests

```sh
tests/vm/run.sh
```

This tries the installed programs of the current worktree in a virtual machine with KWin and a simulated touchpad: the devices, the services, the windows and a second user. Run it after changing any of these, and before a release. It needs `podman`, `qemu` and `/dev/kvm`, but no administrator, and does not touch the devices or the desktop of the computer. Several worktrees can run it at the same time. The first run takes some minutes, because it builds the system; it is kept in `~/.cache/odial-tests`. `tests/vm/run.sh --fresh` builds it again with the newest Tumbleweed; do that if the programs ask for a newer `GLIBC` than it has.

If a test fails, `target/vm` has the log of the machine and a picture of its screen. The tests are in `tests/vm/inside/tests.py`; see a new one fail with broken code. Everything in `tests/vm/system` and the `Containerfile` is part of the system, which is built again when they change.

GitHub runs the same command.

### Touchpad on Windows

GitHub also tries `odial` on Windows, with a virtual touchpad that Windows takes for a real one: touches, the pointer, clicks, and the menu of the program in front. The tests are in `tests/windows-touchpad/tests.py`, and `driver.c` is the touchpad. The workflow `windows-touchpad.yml` is not part of `ci.yml`, so a release does not wait for it. If a test fails, its log and a picture of the screen are among the artifacts of the run.

- Never run `install.ps1` on a computer that somebody uses: it makes Windows trust a new certificate, and adds a driver. It only runs on GitHub's own computers; do not set the variables for that yourself. `build.ps1` installs nothing and works everywhere.
- See a new test fail with broken code there. Two of the first ones did not.
- odial takes a finger as lifted if the touchpad reports nothing for 250 ms. So do something "during a touch" right after a frame.
- odial lets everything pass that a program simulates. Another mouse is `Touchpad.mouse`.
- GitHub has Windows Server 2025. What only Windows 11 or the laptop has stays in `docs/windows-trials.md`.

## Two systems

What is the same everywhere is directly in `src`, `display/src` and `settings/src`. What belongs to one system is in the folders `linux` and `windows` there, which offer the same names as `platform`. The table in the design of `prepare-for-windows`, decision 2, says what each part offers.

- `main` and the shared modules only use `platform`, never `linux` or `windows`. The compiler checks that both have what is used; there is no trait for it.
- Rules that both systems need are shared and tested on both, even if only one uses them so far.
- Dependencies of one system go below `[target.'cfg(target_os = "...")'.dependencies]`, and the features of the crate `windows` one per line.
- Tests for one system start with `#![cfg(target_os = "...")]`, or have it at the single test.
- A part that does nothing yet has the comment `STAND-IN` with the change that replaces it. None may be left: `tests/stand_ins.rs` fails as long as there is one.
- `windows::messages` runs a thread with a window that nobody sees, for everything that Windows tells by messages. Use it instead of another message loop.
- On Windows, the programs stay console programs, so that a shell waits for them and gets their status. `dist/windows.manifest`, which the `build.rs` of each crate puts into them, keeps them from opening a terminal. Do not use `windows_subsystem`.
- Nobody sees what a program on Windows prints without a terminal. So whatever goes wrong while it runs has to go through `tracing` or `log::problem`. Each program has a file in `%LOCALAPPDATA%\odial`: `odial.log`, `odial-session.log`, `odial-display.log` and `odial-settings.log`, and the older messages in `….old.log`.
- The name, version and icon of each program on Windows come from `packaging/windows/resources.rs`, which every `build.rs` uses. The icon `dist/odial.ico` is made from `dist/odial.svg` and, for small sizes, `dist/odial-small.svg` by `cargo run -p odial-display --example icon`.
- Files have LF at the end of lines on both systems, see `.gitattributes`.

## Releases

[docs/releasing.md](docs/releasing.md) describes how a version is published. A new program or installed file also needs an entry in `packaging/odial.spec` and `packaging/test-package.sh`, and for Windows in `packaging/windows/odial.iss` and `packaging/windows/test-installer.ps1`.

Never run `test-installer.ps1` on a computer that somebody uses: it installs and removes odial, and adds an account and services. It only runs with the variables that GitHub sets on its own computers; do not set them yourself.

## Design rules

- Decision logic stays pure: no I/O, and time is passed in, so it can be tested without hardware.
- The daemon runs as the desktop user, never as root. Every account may run it, so it must only act while its user is at the screen. `daemon::operate` asks its `Presence` before every effect; do not rely on an earlier answer.
- On Linux, only odial gets access to the devices: the installed program is setgid `odial`. In `main`, only open the devices inside `with_granted_group`, and use nothing there that the user controls.
- On Windows, every program of the user can read the touchpad, so there is nothing to grant or to give up. A configured `[layout]` therefore comes first, also for touchpads that odial knows.
- On Windows, only Setup has the rights of an administrator. The programs never ask for them, and `odial --session` refuses to run with them. So whatever needs these rights, such as the service of the ASUS dial, belongs into `odial.iss`, and uninstalling must undo it.
- The on-screen dial is a program of its own (`display/`), without extra rights. The settings window (`settings/`) is another one. Nothing that draws, or reads fonts or icons, belongs into `odial`.
- Earlier versions skip settings that they do not know. So add settings to the configuration, but never give an existing one another type or meaning. A new one also belongs into `tests/configs/current.toml`; with a release, a copy of that file is kept under its number.
- Where behaviour differs from the Python driver on purpose, say so in the proposal.
