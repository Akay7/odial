## ADDED Requirements

### Requirement: Touchpad on Windows
GitHub SHALL try odial on Windows with a virtual touchpad that odial finds in the same way as that of the ProArt PX13, for each push to `main` and each pull request. The result SHALL be shown, but SHALL NOT keep a release from being published.

#### Scenario: Touches
- **WHEN** a pull request lets a tap on the dial click in the window under the pointer
- **THEN** the check fails and names the test

#### Scenario: Program in front
- **WHEN** a pull request gives the dial the menu of another program than the one in front
- **THEN** the check fails and names the test

#### Scenario: Touchpad does not work
- **WHEN** Windows does not accept the virtual touchpad
- **THEN** the check fails and says so, and no test is reported as passed

#### Scenario: Failed on Windows
- **WHEN** one of these tests fails
- **THEN** the others still run, and its log and a picture of the screen can be downloaded

### Requirement: No virtual touchpad on other computers
The installation of the virtual touchpad SHALL refuse to run on any computer that is not one of GitHub's own, and SHALL change nothing there.

#### Scenario: Started on a laptop
- **WHEN** somebody starts the installation on their own computer
- **THEN** it ends with the reason, and no certificate, driver or device was added
