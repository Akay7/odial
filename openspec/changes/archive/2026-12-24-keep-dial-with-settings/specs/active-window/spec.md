## ADDED Requirements

### Requirement: Settings window left out
The system SHALL NOT treat odial's settings window as the active window. While it is active, the class, title and executable of the window that was active before SHALL stay available.

#### Scenario: Settings opened from Firefox
- **WHEN** Firefox is active, has its own menu, and the user clicks on the dial to open the settings
- **THEN** the dial keeps the menu of Firefox, also while the user works in the settings window

#### Scenario: Another window
- **WHEN** the settings window is open and the user changes to GIMP
- **THEN** the dial has the functions for GIMP, and keeps them when the user goes back to the settings

#### Scenario: Nothing before
- **WHEN** odial starts while the settings window is the active one
- **THEN** the default functions apply until another window becomes active

### Requirement: Settings window above the dial
On KDE Plasma, the settings window SHALL be above the on-screen dial when it becomes the active window. A click on the dial MAY bring the dial to the front, and a click on the settings window SHALL bring that to the front again. When another window becomes active, it SHALL be an ordinary window again.

#### Scenario: Overlap
- **WHEN** the settings window opens at the place of the dial
- **THEN** all of the settings window can be seen and used, and it covers the dial there

#### Scenario: Dial dragged
- **WHEN** the settings window covers a part of the dial, and the user drags the dial and then clicks on the settings window
- **THEN** the settings window is above the dial again

#### Scenario: Back to work
- **WHEN** the settings window is open and the user activates another window
- **THEN** that window can cover the settings window, and the dial is above both
