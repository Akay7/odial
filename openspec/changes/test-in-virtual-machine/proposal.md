# Proposal

## Why

What the tests cannot reach today is tried by hand on the owner's laptop: the virtual input device, the signals, the services and what KWin puts on top. That needs `sudo`, disturbs the odial in use, and only one version can be tried at a time. So `reload-configuration` and `keep-dial-with-settings` are waiting for it.

## What Changes

- One command builds odial from the current worktree, starts a virtual machine with KDE's window manager and a simulated ProArt touchpad, uses the dial and reports what failed. It needs no `sudo` and changes nothing on the computer.
- Several worktrees can do this at the same time.
- The same command runs on GitHub with the other checks, for every push to `main`, every pull request and every release. A failure stops a release.
- GitHub also runs them every week with the newest Tumbleweed, and tells the owner by email if they fail.
- If a test fails, its logs and pictures of the screen are kept.
- The open laptop tests of the two waiting changes become tests in the machine.

What only the real hardware can show stays a short check on the laptop before a release: the real touchpad, its light, and how the dial feels.

Nothing changes for users of odial. The Python driver has no such tests.

## Capabilities

### New Capabilities

- `system-tests`: trying the complete, installed odial in a virtual machine, locally and on GitHub.

### Modified Capabilities

## Impact

A new folder `tests/vm`, a job in `.github/workflows/ci.yml`, AGENTS.md and docs/releasing.md. No change to the programs. Locally it needs `podman`, `qemu` and access to `/dev/kvm`.
