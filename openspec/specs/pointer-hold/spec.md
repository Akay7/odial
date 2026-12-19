# pointer-hold Specification

## Purpose

Keeps the pointer still while a finger uses the dial, and guarantees that the user gets the touchpad back.

## Requirements

### Requirement: Holding and releasing
The system SHALL switch the touchpad off in KWin while the dial is touched and on again afterwards. It SHALL act on the latest request only, and SHALL release the touchpad when the driver stops.

#### Scenario: Dial touch
- **WHEN** a dial touch starts and later ends
- **THEN** the touchpad is off in between and on afterwards

#### Scenario: Driver stops
- **WHEN** the driver stops during a dial touch
- **THEN** the touchpad is switched on

#### Scenario: KWin does not answer
- **WHEN** switching the touchpad on fails
- **THEN** it is tried again

### Requirement: Touchpad switched off by the user
The system SHALL NOT switch on a touchpad that was already off when the dial touch started.

#### Scenario: Already off
- **WHEN** the user has switched the touchpad off and a dial touch starts and ends
- **THEN** the touchpad stays off

### Requirement: Recovery
The system SHALL record on disk that it holds the touchpad before switching it off. A later start SHALL switch the touchpad on if that record exists, and only then.

#### Scenario: After a crash
- **WHEN** the previous run died while it held the touchpad
- **THEN** the next start switches it on and removes the record

#### Scenario: Normal start
- **WHEN** there is no record
- **THEN** the touchpad's setting is not touched

#### Scenario: Record cannot be written
- **WHEN** the record cannot be written
- **THEN** the touchpad is not switched off
