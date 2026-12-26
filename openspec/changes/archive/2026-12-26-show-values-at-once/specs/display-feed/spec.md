# Spec Delta

## ADDED Requirements

### Requirement: Values without a program
On Windows, the system SHALL answer the value commands `odial --value volume` and `odial --value brightness` itself instead of running them. It SHALL show such a value without a pause, and SHALL read it again for 0.2 seconds after the last change, so that the last picture has the value that Windows has in the end. For a second after it has set the brightness, the value SHALL be the one that it has set.

#### Scenario: One step
- **WHEN** the volume function is open and the finger turns by one step
- **THEN** a picture is sent at once, and more follow until Windows has acted on the step

#### Scenario: Turning the brightness
- **WHEN** the finger turns the brightness steadily down, and Windows still tells older values while the screen changes
- **THEN** the pictures have the values that odial has set, and none goes back up

#### Scenario: More than that in the command
- **WHEN** a value command has anything besides these words, such as `odial --value volume & echo`
- **THEN** it is run like any other command

## MODIFIED Requirements

### Requirement: Pace
The system SHALL send at most one message every 12 milliseconds and only the latest state. If the display cannot take it, the system SHALL try again until it can.

#### Scenario: Fast rotation
- **WHEN** many steps happen within 12 milliseconds
- **THEN** one message shows the result

#### Scenario: Display stalls
- **WHEN** the display stops reading for a while and the dial switches off meanwhile
- **THEN** the dial keeps working, and the display learns that it is off once it reads again

#### Scenario: Driver stops
- **WHEN** the driver stops
- **THEN** the display is told that the dial is off
