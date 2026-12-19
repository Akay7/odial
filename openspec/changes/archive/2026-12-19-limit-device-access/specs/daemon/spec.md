# Spec Delta

## ADDED Requirements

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
