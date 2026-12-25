# Working on odial

odial is a userspace driver for the ASUS DialPad (a virtual dial on the touchpad), written in Rust for Linux.
It is an independent rewrite, inspired by [asus-dialpad-driver](https://github.com/asus-linux-drivers/asus-dialpad-driver) (Python), and licensed under GPL-2.0-or-later. Do not copy code from there.
The first target is the ProArt PX13 (touchpad ASCF1A03 2808:0357) on KDE Plasma 6 Wayland.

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

The tests of the pictures need at least one font on the system. What `display/src/overlay.rs` does is only covered by the system tests.

### System tests

```sh
tests/vm/run.sh
```

This tries the installed programs of the current worktree in a virtual machine with KWin and a simulated touchpad: the devices, the services, the windows and a second user. Run it after changing any of these, and before a release. It needs `podman`, `qemu` and `/dev/kvm`, but no administrator, and does not touch the devices or the desktop of the computer. Several worktrees can run it at the same time. The first run takes some minutes, because it builds the system; it is kept in `~/.cache/odial-tests`. `tests/vm/run.sh --fresh` builds it again with the newest Tumbleweed; do that if the programs ask for a newer `GLIBC` than it has.

If a test fails, `target/vm` has the log of the machine and a picture of its screen. The tests are in `tests/vm/inside/tests.py`; see a new one fail with broken code. Everything in `tests/vm/system` and the `Containerfile` is part of the system, which is built again when they change.

GitHub runs the same command.

## Releases

[docs/releasing.md](docs/releasing.md) describes how a version is published. A new program or installed file also needs an entry in `packaging/odial.spec` and `packaging/test-package.sh`.

## Design rules

- Decision logic stays pure: no I/O, and time is passed in, so it can be tested without hardware.
- The daemon runs as the desktop user, never as root. Every account may run it, so it must only act while its user is at the screen. `daemon::operate` asks `session` before every effect; do not rely on an earlier answer.
- Only odial gets access to the devices: the installed program is setgid `odial`. In `main`, only open the devices inside `with_granted_group`, and use nothing there that the user controls.
- The on-screen dial is a program of its own (`display/`), without extra rights. The settings window (`settings/`) is another one. Nothing that draws, or reads fonts or icons, belongs into `odial`.
- Earlier versions skip settings that they do not know. So add settings to the configuration, but never give an existing one another type or meaning. A new one also belongs into `tests/configs/current.toml`; with a release, a copy of that file is kept under its number.
- Where behaviour differs from the Python driver on purpose, say so in the proposal.
