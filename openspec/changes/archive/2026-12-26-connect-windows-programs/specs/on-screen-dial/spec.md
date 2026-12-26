# Spec Delta

## MODIFIED Requirements

### Requirement: Receiving
The system SHALL listen for messages of its own user, on Linux on a socket in the user's runtime directory, and SHALL ignore messages that it cannot read. Of several waiting messages it SHALL show the last. It SHALL NOT take the place of a display that is running.

#### Scenario: Socket left behind
- **WHEN** an earlier display was killed and left its socket
- **THEN** the new one replaces it

#### Scenario: Second display
- **WHEN** a display is already running
- **THEN** the second one ends with status 2, and the first keeps working
