# touch-input Specification

## Purpose

Gives the dial a clean stream of single-finger touches, whatever else happens on the touchpad.

## Requirements

### Requirement: Single-finger touches
The system SHALL report one finger as a touch that starts at a position, moves and ends. Horizontal and vertical changes that arrive together SHALL be reported as one movement.

#### Scenario: Touch, move and lift
- **WHEN** one finger touches, moves on both axes and lifts
- **THEN** a start with its position, one movement and an end are reported

#### Scenario: Unchanged coordinate
- **WHEN** a new touch has the same horizontal or vertical position as the previous one
- **THEN** it starts at its complete, correct position

#### Scenario: Nothing moved
- **WHEN** the finger rests and the touchpad keeps sending reports
- **THEN** no movement is reported

### Requirement: Several fingers
The system SHALL cancel the touch when another finger joins, and SHALL ignore all fingers until every one has been lifted.

#### Scenario: Second finger joins
- **WHEN** a second finger touches during a touch
- **THEN** the touch is cancelled rather than ended

#### Scenario: One finger remains
- **WHEN** one of two fingers lifts and the other stays and moves
- **THEN** nothing is reported until all fingers lift and a new touch starts

#### Scenario: Finger replaced
- **WHEN** a finger lifts and another lands in the same report
- **THEN** the touch is cancelled rather than moved to the new finger

#### Scenario: Fingers land together
- **WHEN** two fingers land at the same moment
- **THEN** nothing is reported

### Requirement: Lost events
When the kernel drops events, the system SHALL cancel the touch, re-read the touchpad's state and follow only touches that start afterwards.

#### Scenario: Lift lost
- **WHEN** the lift is among the dropped events
- **THEN** the touch is cancelled and the next touch works normally

#### Scenario: Still touched
- **WHEN** a finger is still down after events were dropped
- **THEN** it is ignored until it lifts

#### Scenario: Started while touched
- **WHEN** a finger is already on the touchpad when the driver starts
- **THEN** that finger is ignored until it lifts
