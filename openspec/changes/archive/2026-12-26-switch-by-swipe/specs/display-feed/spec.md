# Spec Delta

## MODIFIED Requirements

### Requirement: Closed dial
While the dial is switched on but closed or hidden, the system SHALL tell the display the same as when it is off, and SHALL NOT run value commands.

#### Scenario: Switched on
- **WHEN** the dial is switched on without a swipe, as at the start of odial
- **THEN** nothing appears on the screen until the dial opens

#### Scenario: Unused
- **WHEN** the dial hides because it has not been touched
- **THEN** the display is told the same as when it is switched off
