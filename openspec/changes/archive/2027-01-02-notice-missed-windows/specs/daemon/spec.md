## ADDED Requirements

### Requirement: Window of a touch
When the system learns of another active window before a touch, it SHALL use the functions for that window from the start of the touch.

#### Scenario: Both at once
- **WHEN** another application with its own functions becomes active, and a finger lands on the dial before the system has done anything about that
- **THEN** the whole touch uses the functions of that application
