## MODIFIED Requirements

### Requirement: Settings window left out
The system SHALL NOT treat odial's settings window as the active window. While it is active, the class, title and executable of the window that was active before SHALL stay available. While it is active and has chosen a menu, the dial SHALL have that menu instead of the one for the window before.

#### Scenario: Settings opened from Firefox
- **WHEN** Firefox is active, has its own menu, and the user clicks on the dial to open the settings
- **THEN** the dial keeps the menu of Firefox

#### Scenario: Another app chosen in the settings
- **WHEN** the user then chooses GIMP in the settings window
- **THEN** the dial has the menu for GIMP, and stays closed if it was closed

#### Scenario: Another window
- **WHEN** GIMP is chosen in the settings window and the user changes to Firefox and back
- **THEN** the dial has the menu for Firefox while that is active, and then the one for GIMP again

#### Scenario: Nothing before
- **WHEN** odial starts while the settings window is the active one
- **THEN** the default functions apply until another window becomes active
