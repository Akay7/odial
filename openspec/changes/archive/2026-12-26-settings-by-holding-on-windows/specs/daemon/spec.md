# Spec Delta

## ADDED Requirements

### Requirement: Settings in front on Windows
On Windows, holding the centre SHALL bring the settings window to the front and make it the active one, whether it was open or not, and also when the user has used neither the mouse nor a key since another window became active. This SHALL NOT press a key or a button and SHALL NOT move the pointer.

#### Scenario: New window
- **WHEN** no settings window is open, and the user holds the centre in a game that fills the screen
- **THEN** the new settings window is in front of the game and active

#### Scenario: Behind another window
- **WHEN** the settings window is open behind a browser, and the user turns the dial for a while and then holds the centre
- **THEN** the settings window is in front of the browser and active

#### Scenario: Minimised
- **WHEN** the settings window is minimised with changes that are not saved, and the user holds the centre
- **THEN** the same window is visible and active, with these changes

#### Scenario: Windows refuses
- **WHEN** Windows does not bring the window to the front, for example because an administrator prompt is open
- **THEN** the dial goes on working, and the log of the settings says so
