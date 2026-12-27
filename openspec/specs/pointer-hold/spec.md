# pointer-hold Specification

## Purpose

Keeps the pointer still while a finger uses the dial, and guarantees that the user gets the touchpad back.

## Requirements

### Requirement: Holding and releasing
On KDE Plasma, the system SHALL switch the touchpad off in KWin while the dial is touched and on again afterwards. It SHALL act on the latest request only, and SHALL release the touchpad when the driver stops.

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
On KDE Plasma, the system SHALL record on disk that it holds the touchpad before switching it off. A later start SHALL switch the touchpad on if that record exists, and only then.

#### Scenario: After a crash
- **WHEN** the previous run died while it held the touchpad
- **THEN** the next start switches it on and removes the record

#### Scenario: Normal start
- **WHEN** there is no record
- **THEN** the touchpad's setting is not touched

#### Scenario: Record cannot be written
- **WHEN** the record cannot be written
- **THEN** the touchpad is not switched off

### Requirement: Holding on Windows
On Windows, the system SHALL keep the pointer still and SHALL suppress clicks and taps while a finger uses the dial, also the click that Windows makes of a tap just after the finger has left. That SHALL also apply to other mice, which Windows does not tell apart. Keys, mouse buttons and scrolling that the dial sends SHALL still arrive.

#### Scenario: Turning
- **WHEN** a finger turns the dial by a full circle
- **THEN** the pointer is where it was before, and nothing was clicked

#### Scenario: Tap on the centre
- **WHEN** tapping to click is switched on and the user taps the centre of the dial
- **THEN** the dial goes one step, and the window under the pointer gets no click

#### Scenario: Function that clicks
- **WHEN** a function sends `BTN_MIDDLE` and the finger turns the dial by one step
- **THEN** the window under the pointer gets one middle click

#### Scenario: Pressed touchpad
- **WHEN** the user presses the touchpad down before touching the dial and lets go on it
- **THEN** no mouse button stays pressed

#### Scenario: Beside the dial
- **WHEN** a finger touches the touchpad outside the dial
- **THEN** the pointer moves as usual, without a noticeable delay

### Requirement: Nothing left held on Windows
On Windows, holding the pointer SHALL end with odial, however it ends, SHALL end after a few seconds if odial hangs, and SHALL NOT change any setting of the touchpad. It SHALL NOT leave a mouse button pressed, also if Windows did not tell odial about every press and release.

#### Scenario: Crash
- **WHEN** odial is killed while a finger is on the dial
- **THEN** the pointer moves again at once, without starting odial again

#### Scenario: odial hangs
- **WHEN** odial no longer handles touches while a finger is on the dial
- **THEN** all mice work again within three seconds, although odial still runs

#### Scenario: Release that odial has not seen
- **WHEN** a press was suppressed, its release went to a prompt of Windows, and the user clicks a few seconds later
- **THEN** the click arrives completely, and no button stays pressed
