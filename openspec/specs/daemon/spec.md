# daemon Specification

## Purpose

Runs the dial as one program that a user can start, check and stop without surprises.

## Requirements

### Requirement: Running the dial
The system SHALL react to touches, to time passing without touches and to the active window changing, and SHALL carry out the dial's effects in order.

#### Scenario: Time passes
- **WHEN** a finger rests on the corner icon for the activation time and no event arrives
- **THEN** the dial switches on

#### Scenario: Window changes
- **WHEN** an application with its own functions becomes active
- **THEN** the dial uses its functions

### Requirement: Stopping
On a termination, interrupt or hang-up signal, or when a device fails, the system SHALL release the pointer and switch the dial off before it ends. A failure SHALL be reported as an error.

#### Scenario: Stopped during a rotation
- **WHEN** the driver is stopped while a finger turns the dial
- **THEN** the pointer is released and the light goes off

#### Scenario: Touchpad disappears
- **WHEN** reading the touchpad fails
- **THEN** the dial is switched off and the program ends with an error, so that it can be started again

### Requirement: Missing parts
The system SHALL run without the light, the desktop connection or the on-screen dial, and SHALL log what is missing. It SHALL refuse to run without a supported touchpad or beside another instance.

#### Scenario: Second instance
- **WHEN** odial is already running
- **THEN** the second one ends with status 2 and the first keeps working

#### Scenario: Unknown touchpad
- **WHEN** there is no layout for the touchpad
- **THEN** the program ends with status 2 and an error that names the touchpad's id and the `[layout]` setting

### Requirement: Configuration file
The system SHALL read the file given with `--config`, or else `odial/config.toml` in the user's configuration directory, or else use the defaults. With `--check` it SHALL only validate the configuration. An unusable configuration SHALL end the program with status 2.

#### Scenario: No file
- **WHEN** the user has no configuration file
- **THEN** the defaults are used

#### Scenario: Named file missing
- **WHEN** the file given with `--config` does not exist
- **THEN** the program ends with status 2 and names the file

#### Scenario: Invalid file
- **WHEN** the configuration is invalid
- **THEN** the program ends with status 2 and names the file and the problem
