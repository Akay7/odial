## ADDED Requirements

### Requirement: Hiding time
The configuration SHALL accept the setting `hide_after`, the number of seconds without a touch of the dial before it disappears from the screen. It SHALL be 5 by default, and 0 SHALL mean never.

#### Scenario: Left out
- **WHEN** the configuration does not mention `hide_after`
- **THEN** the dial hides after 5 seconds

#### Scenario: Never
- **WHEN** `hide_after` is 0
- **THEN** the dial stays on the screen until it is closed or switched off
