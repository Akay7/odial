# Spec Delta

## ADDED Requirements

### Requirement: Opening with the driver's dial
When the touchpad driver of ASUS switches its dial on while odial runs and does not pause, odial's dial SHALL also open. After a start, after a pause, and when a driver with its dial on has only just begun to switch odial's dial, that SHALL stay closed.

#### Scenario: Swipe
- **WHEN** a finger swipes from the corner icon to the centre
- **THEN** the light goes on, and odial's dial appears on the screen

#### Scenario: Started later
- **WHEN** odial starts while the light of the dial is on
- **THEN** odial's dial is on, but not on the screen

#### Scenario: Update of the driver
- **WHEN** odial's dial is off, and the driver of ASUS comes back with its dial on
- **THEN** odial's dial is on, but not on the screen

#### Scenario: After a pause
- **WHEN** the screen was locked while the dial was on, and is unlocked
- **THEN** the dial is on again, but not on the screen

## MODIFIED Requirements

### Requirement: Dial of the touchpad driver
The touchpad driver of ASUS has a dial of its own, which a swipe from the corner icon switches together with the light. While that driver switches the dial, odial's dial SHALL be on exactly while the driver's is, also after a start and after a pause, and odial SHALL NOT switch the light or the dial itself. Without that driver, or with its dial switched off for good, odial SHALL switch the dial and the light as on Linux.

#### Scenario: Swipe
- **WHEN** a finger swipes from the corner icon to the centre, and later again
- **THEN** the light and odial's dial go on together, and later off together

#### Scenario: On before odial starts
- **WHEN** odial starts while the light of the dial is on
- **THEN** odial's dial is on

#### Scenario: Unlocked again
- **WHEN** the screen was locked while the dial was on, and is unlocked
- **THEN** the dial is on again without a swipe

#### Scenario: Holding the icon, or not using the dial
- **WHEN** a finger rests on the corner icon, or nobody touches the dial for the idle timeout
- **THEN** the dial stays as it is

#### Scenario: Driver of Windows
- **WHEN** the touchpad uses the driver of Windows instead of that of ASUS
- **THEN** a swipe switches odial's dial and the light, and the dial goes off after the idle timeout if one is set
