## ADDED Requirements

### Requirement: Reloading the position
On the user signal 1 (`SIGUSR1`) the display SHALL read its configuration again and use the new position from the next time the dial appears. A place that the dial was dragged to SHALL still come first. If the configuration cannot be used, the display SHALL keep the old position and log the problem.

#### Scenario: New position
- **WHEN** the position is changed to `bottom-right`, the display is reloaded and the dial opens
- **THEN** the dial appears at the bottom right

#### Scenario: Dragged before
- **WHEN** the dial has been dragged and the display is reloaded with another position
- **THEN** the dial stays where it was dragged to

#### Scenario: Mistake in the file
- **WHEN** the configuration is invalid and the display is reloaded
- **THEN** the display keeps running with the old position
