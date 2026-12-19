# Proposal

## Why

Most libraries may only be passed on together with their copyright notice and licence text, also inside a finished program. The package and the release archive do not contain them. `odial-settings` also contains the font Cantarell, which a library brings along and which has a licence of its own. Apart from that, the built-in command that reads the volume is nearly the same as in the Python project, while odial promises not to copy from it.

## What Changes

- `packaging/notices.py` collects the licence texts of all libraries in the three programs into `THIRD-PARTY.txt`. It runs while the package and the release archive are built, so the file always fits the libraries used. It also takes the notices at the top of source files and in the descriptions of the Wayland protocols, and fails if a library comes without a text. The notices of the Rust standard library are kept in a file, because cargo does not list it and openSUSE does not ship them.
- The package and the archive contain that file and the licence of the font. The package names `OFL-1.1` among its licences.
- The built-in Volume function reads the volume with a command written for odial. It shows the same as before.

## Capabilities

### New Capabilities

### Modified Capabilities

- `installation`: the package contains the notices.
- `releases`: the archive contains the notices.
- `configuration`: the volume gets a scenario of its own.

## Impact

`packaging/`, `LICENSES/`, `config/default.toml`, the release workflow and README. Building the package needs Python; the programs do not. Your own configuration stays as it is.
