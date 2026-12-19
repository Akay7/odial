# Spec Delta

## ADDED Requirements

### Requirement: Opening the settings
A left click on the dial SHALL open the settings window. While a settings window is open, however it was opened, a click SHALL NOT open another one.

#### Scenario: Click
- **WHEN** the dial is on the screen and the user clicks on it with the left button
- **THEN** the settings window opens

#### Scenario: Not installed
- **WHEN** the settings program is missing
- **THEN** the dial goes on working and the log says what is missing

## MODIFIED Requirements

### Requirement: Overlay
The picture SHALL be above other windows, SHALL NOT take the keyboard focus, and SHALL let mouse clicks beside the dial through. It SHALL only exist while the dial is on.

#### Scenario: Dial used while typing
- **WHEN** the dial switches on while the user types in a window
- **THEN** the window keeps the focus, and clicks beside the dial reach what is below

#### Scenario: Screen removed
- **WHEN** the screen with the picture is switched off or unplugged while the dial is on
- **THEN** the picture appears on another screen, or as soon as there is one again

#### Scenario: Dial off
- **WHEN** the dial switches off or odial stops
- **THEN** the picture disappears
