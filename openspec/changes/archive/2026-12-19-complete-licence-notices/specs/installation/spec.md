# Spec Delta

## MODIFIED Requirements

### Requirement: openSUSE package
One openSUSE package SHALL install all programs, the settings window with its entry among the desktop's programs, the udev rules and the services with the same access rights as the manual installation. It SHALL create the group `odial` without members and SHALL load `uinput` at startup. It SHALL NOT switch the services on. It SHALL contain the texts of the licences that its programs are passed on under, and the copyright notices and licence texts of everything that is built into them.

#### Scenario: Fresh installation
- **WHEN** an administrator installs the package
- **THEN** only `/usr/bin/odial` gets the group `odial`, and the services start the programs in `/usr/bin`

#### Scenario: Settings window
- **WHEN** the package is installed and the user clicks on the dial or searches for "dial" in the program menu
- **THEN** `/usr/bin/odial-settings` opens, without extra rights and without installing anything else

#### Scenario: Library without a licence text
- **WHEN** a library in one of the programs comes without a licence text
- **THEN** the package is not built
