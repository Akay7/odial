## ADDED Requirements

### Requirement: Saving keeps the dial on
Saving SHALL make a running odial and its display use the new configuration without restarting them. If a service cannot be reloaded, it SHALL be restarted instead.

#### Scenario: Trying a change
- **WHEN** the dial is on and the user saves a changed menu in the settings window
- **THEN** the dial is still on and has the new menu

#### Scenario: Service of an older version
- **WHEN** the service file is from a version without reloading
- **THEN** saving restarts the service, and the new menu is used
