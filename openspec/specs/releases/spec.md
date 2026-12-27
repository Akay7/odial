# releases Specification

## Purpose

Publishes a version of odial from a tag, and only if everything passes.

## Requirements

### Requirement: Publishing a version
A version tag SHALL publish a GitHub release with the built programs for Linux, the files to install them and the same licence texts and notices as in the package, and with the installer for Windows, and SHALL send the same version to the openSUSE Build Service if an account for it is set. Nothing SHALL be published if the tag differs from the version in any `Cargo.toml`, or if the checks, the package build or the installer build fail.

#### Scenario: Version tag
- **WHEN** the tag `v0.2.0` is pushed, the crates have version 0.2.0 and everything passes
- **THEN** release 0.2.0 appears on GitHub with the archive for Linux and the installer for Windows, and OBS gets its sources

#### Scenario: Forgotten version number
- **WHEN** the tag `v0.2.0` is pushed while a crate still has version 0.1.0
- **THEN** nothing is published

#### Scenario: No OBS account
- **WHEN** no OBS account is set in the repository
- **THEN** the GitHub release still appears

#### Scenario: Installer cannot be built
- **WHEN** the tag is pushed and the installer for Windows cannot be built or does not pass its check
- **THEN** nothing is published, also not for Linux
