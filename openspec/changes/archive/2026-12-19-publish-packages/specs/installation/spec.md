# Spec Delta

## ADDED Requirements

### Requirement: openSUSE package
The openSUSE package SHALL install the programs, the udev rules and the services with the same access rights as the manual installation. It SHALL create the group `odial` without members and SHALL load `uinput` at startup. It SHALL NOT switch the services on.

#### Scenario: Fresh installation
- **WHEN** an administrator installs the package
- **THEN** only `/usr/bin/odial` gets the group `odial`, and the services start the programs in `/usr/bin`
