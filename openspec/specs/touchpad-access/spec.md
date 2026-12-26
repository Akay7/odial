# touchpad-access Specification

## Purpose

Connects odial to the right touchpad without configuration, and keeps following it when the kernel drops events.

## Requirements

### Requirement: Finding the touchpad
On Linux, the system SHALL find the built-in ASUS touchpad by its device name, and SHALL report its vendor and product id, its input device and its `hidraw` device. Touchscreens, mice and other makers' touchpads SHALL NOT be chosen.

#### Scenario: ProArt PX13
- **WHEN** the system has `ASCF1A03:00 2808:0357 Mouse`, `ASCF1A03:00 2808:0357 Touchpad` and an ELAN touchscreen
- **THEN** the device named Touchpad is found with id 2808:0357

#### Scenario: No touchpad
- **WHEN** there is no such device
- **THEN** nothing is found, so the caller can explain it

### Requirement: Following touches
The system SHALL read the touchpad without taking it from the desktop. On Linux, when events were dropped it SHALL discard what it had already read and ask the touchpad for its current state.

#### Scenario: Events dropped
- **WHEN** a batch of events contains the kernel's drop marker
- **THEN** the touch is cancelled, the rest of the batch is discarded and the state is read once

### Requirement: Touchpad on Windows
On Windows, the system SHALL find the built-in ASUS touchpad among the precision touchpads, SHALL report its vendor and product id, and SHALL read touches and switch its light with the rights of an ordinary user and without a driver of its own. Positions SHALL be in the same units as on Linux.

#### Scenario: ProArt PX13
- **WHEN** odial starts on a ProArt PX13 with Windows
- **THEN** it finds the touchpad `2808:0357` and uses the same layout as on Linux

#### Scenario: Another touchpad
- **WHEN** only a touchpad of another maker is connected
- **THEN** none is found

#### Scenario: Another program is active
- **WHEN** an ordinary program is active and the user touches the dial
- **THEN** odial gets the touches

#### Scenario: Touchpad comes back
- **WHEN** the computer wakes up from sleep
- **THEN** the dial works again without help from the user

### Requirement: Fingers on Windows
On Windows, the rules for one and for several fingers SHALL be the same as on Linux. As there, a contact SHALL count also if the touchpad marks it as not meant, because it does that to every touch that begins at the corner icon. If reports are missing or cannot be read while a finger is down, or have waited for more than a second, the system SHALL cancel the touch.

#### Scenario: Two-finger scrolling
- **WHEN** two fingers scroll across the dial
- **THEN** the dial does nothing

#### Scenario: Swipe from the corner icon
- **WHEN** a finger swipes from the corner icon to the centre, and the touchpad marks it as not meant all the way
- **THEN** the dial switches on

#### Scenario: Lift not reported
- **WHEN** a finger is down and no report has come for a quarter of a second
- **THEN** the touch is cancelled, and the next touch works normally

#### Scenario: Computer was busy
- **WHEN** odial could not react to a finger for more than a second
- **THEN** it does not catch up on what the finger did meanwhile, and the next touch works normally
