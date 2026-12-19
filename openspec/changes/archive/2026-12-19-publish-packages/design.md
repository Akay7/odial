# Design

## The package is built from a source archive with all dependencies

OBS builds without network, so `packaging/sources.sh` packs the committed files and the vendored crates. GitHub Actions sends these files to OBS instead of OBS fetching them, which also works while the GitHub repository is private.

## One package recipe, tested before the release

The same `packaging/odial.spec` is built, with the tests, in a Tumbleweed container for every change. `packaging/test-package.sh` then installs the result there and checks access rights, group and services. A broken recipe therefore shows up before a tag, not on OBS after it.

## Paths

The package installs to `/usr/bin` and `/usr/lib`. The service files in `dist/` keep `/usr/local/bin` for the manual installation, and the recipe changes that path.

## Services are not switched on by the package

openSUSE leaves that to the distribution's presets, so the administrator runs one `systemctl --global enable`, as in the manual installation.

## Signing in to OBS

With an SSH key made only for this, not the account's password. Until the OBS account is set in the repository, the step is skipped and the GitHub release still appears.
