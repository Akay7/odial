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

### Requirement: Extra access
When the program file grants a group, the system SHALL use it only to open the devices, and SHALL give it up for good before it reads the configuration, connects to the desktop or starts a command. It SHALL then keep the user's other programs from taking the open devices, SHALL NOT log touches, and SHALL use the built-in layout if it knows the touchpad.

#### Scenario: Reading the configuration
- **WHEN** the configuration file is readable for the granted group but not for the user
- **THEN** odial cannot read it

#### Scenario: Commands
- **WHEN** the dial starts a command
- **THEN** the command has neither the group nor the open devices

#### Scenario: Configuration of another program
- **WHEN** another program of the user starts odial with a layout as large as the touchpad
- **THEN** the dial keeps its real size, so touches elsewhere stay unknown

#### Scenario: Started from the build directory
- **WHEN** the program file grants no group
- **THEN** odial works with the access that the user has

### Requirement: Several accounts
The system SHALL act only while a session of its own user is the active one at the screen. It SHALL learn that from the system's login manager and not from anything the user controls. When another user's session becomes active, it SHALL switch the dial off, release the pointer and ignore touches without logging them.

#### Scenario: Switching users
- **WHEN** the dial is on and another user's session comes to the screen
- **THEN** the dial switches off, and touches do nothing until the first user is back

#### Scenario: Started remotely
- **WHEN** a user starts odial over ssh while someone else is at the screen
- **THEN** it does nothing, not even to the light, and creates no input device

### Requirement: Asking before acting
The system SHALL ask the login manager immediately before it acts, and SHALL discard touches that waited for more than a second. If it cannot tell who is at the screen, it SHALL end with an error.

#### Scenario: Stopped and continued
- **WHEN** a user stops their odial, another user comes to the screen and touches the dial, and then the first odial goes on
- **THEN** it does nothing with these touches

#### Scenario: Login manager lost
- **WHEN** the connection to the login manager is lost
- **THEN** odial switches the dial off and ends with an error

### Requirement: Missing access
When the touchpad may not be opened, the error SHALL say that odial has to be set up once by an administrator.

#### Scenario: Run from a copy
- **WHEN** a copy of the program that grants no group is started and the user has no access to the touchpad
- **THEN** it ends with status 2 and an error that points to the setup

#### Scenario: Access is late
- **WHEN** the installed odial may not open the touchpad yet, because the device has just come back
- **THEN** it ends with status 1, so that it is started again
