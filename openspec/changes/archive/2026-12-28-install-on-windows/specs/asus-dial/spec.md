# Spec Delta

## Purpose

Keeps odial and the dial that ASUS installs on Windows from reacting to the same touches, without taking anything from the user for good.

## ADDED Requirements

### Requirement: Switching the ASUS dial off
If the ASUS dial can start or runs, the installer SHALL offer to end it and to keep its service `ASUSDialService` from starting, and SHALL do so only if the user agrees. It SHALL NOT delete or change files of ASUS, and SHALL NOT touch other services or the touchpad driver of ASUS.

#### Scenario: Agreed
- **WHEN** the user leaves the offer selected and installs odial
- **THEN** the ASUS dial is off, also after a restart, the touchpad moves the pointer as before, and the swipe from the corner icon switches odial's dial

#### Scenario: Declined
- **WHEN** the user deselects the offer
- **THEN** the service of ASUS is as it was, and odial waits

#### Scenario: Unattended installation
- **WHEN** the installer runs without a window and nobody asked for the offer
- **THEN** the service of ASUS is as it was

#### Scenario: Nothing to switch off
- **WHEN** the ASUS dial is not installed, or its service is already switched off
- **THEN** the installer does not show the offer

#### Scenario: A service does not stop
- **WHEN** the user agreed and the service of the ASUS dial does not end
- **THEN** odial is installed, the installer says that the ASUS dial is off after the next restart, and the service does not start again

### Requirement: Bringing the ASUS dial back
Uninstalling odial SHALL give the service, if its installer switched it off and it is still switched off, the start type it had before, and SHALL start it if it ran. If that fails, the uninstaller SHALL say how to do it by hand.

#### Scenario: Uninstalled
- **WHEN** odial switched the ASUS dial off, was updated twice, and is then uninstalled
- **THEN** the ASUS dial works as before the first installation

#### Scenario: Never switched off
- **WHEN** the user declined the offer and switched the service off without odial
- **THEN** uninstalling odial does not switch it on

#### Scenario: Changed meanwhile
- **WHEN** odial switched the ASUS dial off, and an update of ASUS or the user has given its service another start type since
- **THEN** uninstalling odial leaves the service as it is

#### Scenario: Removed meanwhile
- **WHEN** odial switched the ASUS dial off, the user removed the software of ASUS, and then uninstalls odial
- **THEN** odial is removed without an error, and nothing of ASUS is created
