# Spec Delta

## MODIFIED Requirements

### Requirement: Opening the settings
A left click on the dial SHALL open the settings window and SHALL leave the dial on the screen. While a settings window is open, however it was opened, a click SHALL NOT open another one. On KDE Plasma and on Windows it SHALL then bring that window to the front and make it the active one.

#### Scenario: Click
- **WHEN** the dial is on the screen and the user clicks on it with the left button
- **THEN** the settings window opens, and the dial stays where it is

#### Scenario: Click just before the dial would hide
- **WHEN** the user clicks on the dial shortly before it would hide, and the settings window needs a second to open
- **THEN** the dial stays on the screen

#### Scenario: Not installed
- **WHEN** the settings program is missing
- **THEN** the dial goes on working and the log says what is missing

#### Scenario: Window minimised
- **WHEN** the settings window is minimised and the user clicks on the dial
- **THEN** that window is visible and active again, with everything that was entered in it

#### Scenario: Window behind another one
- **WHEN** another window covers the settings window and the user clicks on the dial
- **THEN** the settings window is in front of it
