## MODIFIED Requirements

### Requirement: Overlay
The picture SHALL be above other windows, except that the active settings window MAY cover it. It SHALL NOT take the keyboard focus, and SHALL let mouse clicks beside the dial through. It SHALL only exist while the dial is on.

#### Scenario: Dial used while typing
- **WHEN** the dial switches on while the user types in a window
- **THEN** the window keeps the focus, and clicks beside the dial reach what is below

#### Scenario: Full screen
- **WHEN** the dial opens while a window fills the whole screen and no settings window is open
- **THEN** the dial is above that window

#### Scenario: Full screen with the settings behind
- **WHEN** a settings window is open on KDE Plasma, and the dial opens while another window is active and fills the whole screen
- **THEN** the dial is above that window

#### Scenario: Screen removed
- **WHEN** the screen with the picture is switched off or unplugged while the dial is on
- **THEN** the picture appears on another screen, or as soon as there is one again

#### Scenario: Dial off
- **WHEN** the dial switches off or odial stops
- **THEN** the picture disappears
