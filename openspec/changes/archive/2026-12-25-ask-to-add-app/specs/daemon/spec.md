## MODIFIED Requirements

### Requirement: Opening the settings from the touchpad
Holding the centre SHALL do the same as a click on the dial on the screen, also without a display or with the picture switched off. The settings SHALL run without the access that odial has to the devices, and SHALL outlive odial.

#### Scenario: Game in full screen
- **WHEN** a game without a menu of its own fills the screen, and the user holds the centre
- **THEN** the settings window is in front of the game and active, and asks whether to add it

#### Scenario: Already open
- **WHEN** a settings window is open behind the game and the user holds the centre
- **THEN** that window comes to the front, and no other one opens

#### Scenario: Not installed
- **WHEN** the settings program is missing
- **THEN** the dial goes on working and the log says what is missing

#### Scenario: Someone else at the screen
- **WHEN** another user is at the screen and holds the centre
- **THEN** no settings of the first user open
