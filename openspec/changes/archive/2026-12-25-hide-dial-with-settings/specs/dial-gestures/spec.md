## MODIFIED Requirements

### Requirement: Idle switch-off
The system SHALL switch the dial off when no finger has touched for the idle timeout, if one is configured and no settings window keeps the dial. A touch in progress SHALL prevent it.

#### Scenario: Idle
- **WHEN** the idle timeout passes after the last finger lifted
- **THEN** the dial switches off

#### Scenario: Finger resting
- **WHEN** a finger stays on the touchpad longer than the idle timeout
- **THEN** the dial stays on

### Requirement: Hiding when unused
Unless it is switched off in the configuration, the system SHALL take the dial off the screen when no finger has touched the dial for the configured time and no settings window keeps the dial. Touches elsewhere SHALL NOT postpone this, and a finger on the dial SHALL prevent it. The dial SHALL stay switched on.

#### Scenario: Working with the pointer
- **WHEN** the dial is open and the user keeps moving the pointer with the touchpad
- **THEN** the dial still disappears

#### Scenario: Finger resting on the dial
- **WHEN** a finger stays on the dial longer than that time
- **THEN** the dial stays on the screen, and the time starts when the finger lifts

#### Scenario: Idle later
- **WHEN** the dial has hidden and the idle timeout passes
- **THEN** the dial switches off

### Requirement: Staying while the settings are open
While a settings window of the user is open and not known to be hidden, however it was opened, the system SHALL NOT hide the dial or switch it off because it is unused. When the last one closes, the dial SHALL stay for at most the configured times from then on, unless it is used. When the last one is hidden, it SHALL stay for exactly these times. Closing the dial with the centre and switching it off at the corner icon SHALL work as always.

#### Scenario: Working in the settings
- **WHEN** the dial is on the screen and the user works in the settings window for ten minutes without touching the dial
- **THEN** the dial is still on the screen

#### Scenario: Settings closed
- **WHEN** the settings window closes and the dial is not touched
- **THEN** the dial hides within `hide_after`, and switches off within the idle timeout

#### Scenario: Settings minimised
- **WHEN** the dial is on the screen, the user minimises the settings window and does not touch the dial
- **THEN** the dial hides `hide_after` later, or stays if that is 0

#### Scenario: Settings shown again
- **WHEN** the settings window is shown again and the dial opens
- **THEN** the dial stays on the screen

#### Scenario: Settings beside the program
- **WHEN** another window is active, and the settings window is beside or behind it
- **THEN** the dial stays on the screen

#### Scenario: Closed by the user
- **WHEN** the settings window is open and the user closes the dial with the centre
- **THEN** the dial leaves the screen and stays away until it is touched

#### Scenario: Dial not on the screen
- **WHEN** the settings are opened from the program menu while the dial is closed or off
- **THEN** the dial stays closed or off
