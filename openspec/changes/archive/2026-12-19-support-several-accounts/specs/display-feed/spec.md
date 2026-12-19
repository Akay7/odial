# Spec Delta

## ADDED Requirements

### Requirement: Own display only
The system SHALL only send messages to a socket that belongs to its own user.

#### Scenario: Another account's display
- **WHEN** the socket belongs to another user
- **THEN** nothing is sent, and the dial works as without a display
