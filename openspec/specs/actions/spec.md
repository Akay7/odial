# actions Specification

## Purpose

Defines the effect on the desktop of each action a user can configure.

## Requirements

### Requirement: Key combinations
The system SHALL press the keys in the configured order and then release them in reverse order.

#### Scenario: Undo
- **WHEN** the action is Ctrl and Z
- **THEN** Ctrl goes down, Z goes down, Z goes up and Ctrl goes up

### Requirement: Scrolling
The system SHALL scroll by whole wheel steps and SHALL also send the matching high-resolution value.

#### Scenario: Two steps down
- **WHEN** the action scrolls by -2
- **THEN** the wheel moves by -2 and its high-resolution value by -240

### Requirement: Commands
The system SHALL run commands with the shell and SHALL NOT wait for them. A command that cannot start or fails SHALL be logged.

#### Scenario: Slow command
- **WHEN** a command takes long
- **THEN** the dial keeps working meanwhile

### Requirement: Virtual device
The system SHALL send keys and scrolling through a virtual pointing device that offers every key used anywhere in the configuration.

#### Scenario: Key of one application
- **WHEN** only one application's profile uses a key
- **THEN** the virtual device can send it
