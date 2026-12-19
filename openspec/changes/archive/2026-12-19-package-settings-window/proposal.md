# Proposal

## Why

The settings window came after the package. A click on the dial opens it, so without it in the package that click would do nothing.

## What Changes

- The package `odial` also contains `odial-settings` and its entry among the desktop's programs. It stays one package with three programs: they need the same version, and only `odial` gets access to the devices.
- The archive of a GitHub release contains the program, too.
- The licence of the package names both cases: GPL-2.0-or-later for `odial` and `odial-display`, GPL-3.0-or-later for `odial-settings`, because of its libraries under the Apache License 2.0. The package and the archive contain the texts of all three licences.

## Capabilities

### New Capabilities

### Modified Capabilities

- `installation`: what the openSUSE package contains.

## Impact

`packaging/odial.spec`, `packaging/test-package.sh`, the workflows and README. The window loads two libraries only when it starts, which the package tools cannot see, so the recipe names them: `libwayland-client0` and `libxkbcommon0`. It also names `fontconfig`, which `odial-display` runs to find the font. The programs are built one by one, because cargo would otherwise build a different `odial-display` than the README does.
