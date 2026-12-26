# Spec Delta

## MODIFIED Requirements

### Requirement: Running the dial
The system SHALL react to touches, to time passing without touches and to the active window changing, and SHALL carry out the dial's effects in order.

#### Scenario: Time passes
- **WHEN** a swipe has opened the dial and no event arrives for the time after which an unused dial hides
- **THEN** the dial leaves the screen

#### Scenario: Window changes
- **WHEN** an application with its own functions becomes active
- **THEN** the dial uses its functions
