# Spec Delta

## ADDED Requirements

### Requirement: Touches in messages
While the dial is open, each message SHALL carry a number that changes whenever the user does something on the dial, and stays the same when only the active window or a value has changed.

#### Scenario: Same place again
- **WHEN** a finger lands on the open dial without changing anything, such as on the selected slice
- **THEN** a message with a new number is sent

#### Scenario: Another window
- **WHEN** the dial is open and a window with another menu becomes active
- **THEN** the message with the new menu has the same number as the one before
