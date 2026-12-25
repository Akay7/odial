## ADDED Requirements

### Requirement: Window in front
On KDE Plasma, every message that shows the dial SHALL also tell whether another window than the settings is the active one, and a change of that SHALL be sent like a change of the picture. Without a report from the desktop, the message SHALL leave it out.

#### Scenario: Back to the game
- **WHEN** the dial is on the screen, and the user changes from the settings to a game
- **THEN** the display is told that another window is active

#### Scenario: Older display
- **WHEN** the display does not know this part of the message
- **THEN** it shows the dial as before
