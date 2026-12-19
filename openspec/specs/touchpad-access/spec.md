# touchpad-access Specification

## Purpose

Connects odial to the right touchpad without configuration, and keeps following it when the kernel drops events.

## Requirements

### Requirement: Finding the touchpad
The system SHALL find the built-in ASUS touchpad by its device name, and SHALL report its vendor and product id, its input device and its `hidraw` device. Touchscreens, mice and other makers' touchpads SHALL NOT be chosen.

#### Scenario: ProArt PX13
- **WHEN** the system has `ASCF1A03:00 2808:0357 Mouse`, `ASCF1A03:00 2808:0357 Touchpad` and an ELAN touchscreen
- **THEN** the device named Touchpad is found with id 2808:0357

#### Scenario: No touchpad
- **WHEN** there is no such device
- **THEN** nothing is found, so the caller can explain it

### Requirement: Following touches
The system SHALL read the touchpad without taking it from the desktop. When events were dropped it SHALL discard what it had already read and ask the touchpad for its current state.

#### Scenario: Events dropped
- **WHEN** a batch of events contains the kernel's drop marker
- **THEN** the touch is cancelled, the rest of the batch is discarded and the state is read once
