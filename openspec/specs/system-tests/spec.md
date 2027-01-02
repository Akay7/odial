# system-tests Specification

## Purpose

Tries the installed odial as a whole in a virtual machine with KWin and a simulated touchpad, on any computer and on GitHub, without touching the computer that it runs on.

## Requirements

### Requirement: Isolated system tests
One command SHALL try the programs of the current worktree in a virtual machine with a kernel, devices, users and a desktop of its own. It SHALL NOT need administrator rights, and SHALL NOT change or use the devices, services, desktop or configuration of the computer it runs on.

#### Scenario: Run beside the installed odial
- **WHEN** the tests run on a computer where odial is in use
- **THEN** that odial goes on undisturbed, and no input device appears on that computer

#### Scenario: Several worktrees
- **WHEN** the tests run in two worktrees at the same time
- **THEN** each tests its own programs, and neither affects the result of the other

#### Scenario: No virtualisation
- **WHEN** `/dev/kvm` is missing or may not be used
- **THEN** the command fails and says so, and does not report the tests as passed

### Requirement: Simulated touchpad
The machine SHALL have a simulated touchpad that odial finds in the same way as that of the ProArt PX13. Tests SHALL be able to touch it and to see whether its light is on.

#### Scenario: Switching on
- **WHEN** a finger swipes from the corner icon towards the centre of the simulated touchpad
- **THEN** odial switches the dial on, and the light of the simulated touchpad is on

### Requirement: Tested behaviour
The tests SHALL install odial with the access rights, udev rules and services that users get, and SHALL cover at least the scenarios below on KWin.

#### Scenario: Second virtual device
- **WHEN** one open `/dev/uinput` creates a device, removes it and creates another
- **THEN** the second device has the new keys

#### Scenario: Reload
- **WHEN** the dial is on, a function with a new key is added and the services are reloaded
- **THEN** neither service has restarted, the light is still on, and turning the dial sends the new key

#### Scenario: Mistake in the file
- **WHEN** the services are reloaded with a mistake in the file
- **THEN** the dial works as before

#### Scenario: Settings and dial
- **WHEN** a window with its own menu is active, the dial is clicked and the settings window opens
- **THEN** the dial stays on the screen longer than `hide_after` with the menu of that window, and the settings window is above it where they overlap

#### Scenario: Another user
- **WHEN** another user's session comes to the screen
- **THEN** the light goes off, and the first user's odial does nothing with touches until that user is back

### Requirement: Checks on GitHub
The system tests SHALL run on GitHub for each push to `main`, each pull request and each version tag, without access to secrets. Nothing SHALL be published if they fail or could not run.

#### Scenario: Pull request
- **WHEN** a pull request breaks reloading
- **THEN** its checks fail and name the test

#### Scenario: Release
- **WHEN** a version tag is pushed and a system test fails
- **THEN** no release appears and OBS gets nothing

### Requirement: Weekly run
GitHub SHALL run the system tests every week with the newest openSUSE Tumbleweed, also if odial has not changed, and a failure SHALL reach the owner as a notification. The other runs SHALL use the last system that passed, if it is still stored.

#### Scenario: Tumbleweed breaks odial
- **WHEN** a new KWin breaks the dial and nobody has changed odial
- **THEN** the weekly run fails, and the owner is notified

#### Scenario: Release in the meantime
- **WHEN** the weekly run has failed because of Tumbleweed and a version tag is pushed
- **THEN** the release is tested with the last system that passed

### Requirement: Finding the cause
When a test fails, the command SHALL name it and SHALL keep the logs of the machine and a picture of its screen. On GitHub they SHALL be offered for download.

#### Scenario: Failed on GitHub
- **WHEN** a system test fails on GitHub
- **THEN** the logs and the picture can be downloaded from that run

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
