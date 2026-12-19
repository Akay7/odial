# Proposal

## Why

odial can only be installed by building it and copying files by hand, and updating means doing that again. Nothing checks a change on another computer than the developer's.

## What Changes

- GitHub Actions runs the checks and builds the openSUSE package for every change on `main` and every pull request.
- A version tag such as `v0.1.0` publishes a GitHub release with the built programs, and sends the same version to the openSUSE Build Service (OBS), which builds, signs and hosts it for `zypper`.
- An RPM package for openSUSE Tumbleweed. It creates the group, the device access and the services, so the only step left is switching the services on.

Different from the Python driver on purpose: that one is installed by a script and has no openSUSE package.

Not covered: the official openSUSE distribution, which needs a security review of the group access first, and other distributions or processors.

## Capabilities

### New Capabilities

- `releases`: what a version tag publishes, and what stops it.

### Modified Capabilities

- `installation`: the package as a second way to install, with the same access rules.

## Impact

New: `.github/workflows/`, `packaging/` and `docs/releasing.md`. The programs do not change. The manual installation keeps working, but the two must not be mixed: files in `/usr/local` and `/etc` win over the package's.
