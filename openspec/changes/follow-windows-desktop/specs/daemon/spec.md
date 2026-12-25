# Spec Delta

## ADDED Requirements

### Requirement: Who is at the screen on Windows
On Windows, the system SHALL act only while its session is the one at the computer's own screen, the screen is not locked, and Windows does not cover the desktop with its own prompt for an administrator. It SHALL learn that from Windows, also immediately before it acts, and SHALL otherwise switch the dial off, release the pointer and ignore touches.

#### Scenario: Switching users
- **WHEN** the dial is on and another user signs in without the first one signing out
- **THEN** the dial of the first user switches off, and touches do nothing in that session until the user is back

#### Scenario: Locked
- **WHEN** the user locks the screen while the dial is on
- **THEN** the dial switches off, and works again after unlocking

#### Scenario: Prompt for an administrator
- **WHEN** Windows darkens the screen to ask for an administrator while a finger is on the dial
- **THEN** the dial switches off, and the pointer is free when the prompt is gone

#### Scenario: Remote desktop
- **WHEN** odial runs in a remote desktop session
- **THEN** it does nothing, not even to the light
