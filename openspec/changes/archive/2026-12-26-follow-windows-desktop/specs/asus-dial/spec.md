# Spec Delta

## Purpose

Keeps odial and the dial that ASUS installs on Windows from reacting to the same touches, without taking anything from the user for good.

## ADDED Requirements

### Requirement: Never both
On Windows, odial SHALL NOT use the touchpad while the service of the ASUS dial, `ASUSDialService`, is anything but stopped. It SHALL ask Windows for that immediately before it acts. It SHALL also notice within a few seconds when it is started or stopped, and SHALL pause or go on without being restarted.

#### Scenario: ASUS dial left on
- **WHEN** odial starts while the ASUS dial runs
- **THEN** odial ignores touches, does not change the light, and the log names the service that is in the way

#### Scenario: Switched on again by an update
- **WHEN** an update by ASUS starts its dial while odial's dial is on
- **THEN** odial's dial leaves the screen, and from then on odial ignores touches and leaves the light alone

#### Scenario: Touched before odial has noticed
- **WHEN** the service of the ASUS dial has just been started and the user turns odial's dial at once
- **THEN** odial does nothing with that touch and pauses

#### Scenario: Switched off later
- **WHEN** the user stops that service while odial waits
- **THEN** odial's dial works, and is on if the light is on

#### Scenario: No ASUS dial
- **WHEN** the software of ASUS is not installed
- **THEN** odial works

#### Scenario: Windows does not tell
- **WHEN** Windows refuses to tell odial whether this service runs
- **THEN** odial waits as if it ran, and the log says why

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
- **WHEN** a finger rests on the corner icon for the activation time, or nobody touches the dial for the idle timeout
- **THEN** the dial stays as it is

#### Scenario: Driver of Windows
- **WHEN** the touchpad uses the driver of Windows instead of that of ASUS
- **THEN** a swipe or holding the icon switches odial's dial and the light, and the dial goes off after the idle timeout
