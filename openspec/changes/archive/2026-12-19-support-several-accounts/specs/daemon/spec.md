# Spec Delta

## ADDED Requirements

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
