## ADDED Requirements

### Requirement: Window for the settings
The system SHALL tell the settings window the class, executable and title of the window that was used last, when it asks.

#### Scenario: Settings opened from a game
- **WHEN** a game is active, and the user clicks on the dial to open the settings
- **THEN** the settings window gets the class, executable and title of the game

#### Scenario: Nothing before
- **WHEN** no window has been active before the settings window
- **THEN** all three are empty

#### Scenario: Program replaced
- **WHEN** the file of the program was replaced while it runs, for example by an update
- **THEN** the executable is still the path that it was started from
