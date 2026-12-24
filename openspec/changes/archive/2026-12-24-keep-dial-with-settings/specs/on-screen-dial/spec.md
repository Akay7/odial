## MODIFIED Requirements

### Requirement: Opening the settings
A left click on the dial SHALL open the settings window and SHALL leave the dial on the screen. While a settings window is open, however it was opened, a click SHALL NOT open another one.

#### Scenario: Click
- **WHEN** the dial is on the screen and the user clicks on it with the left button
- **THEN** the settings window opens, and the dial stays where it is

#### Scenario: Click just before the dial would hide
- **WHEN** the user clicks on the dial shortly before it would hide, and the settings window needs a second to open
- **THEN** the dial stays on the screen

#### Scenario: Not installed
- **WHEN** the settings program is missing
- **THEN** the dial goes on working and the log says what is missing

### Requirement: Overlay
The picture SHALL be above other windows, except that the active settings window MAY cover it. It SHALL NOT take the keyboard focus, and SHALL let mouse clicks beside the dial through. It SHALL only exist while the dial is on.

#### Scenario: Dial used while typing
- **WHEN** the dial switches on while the user types in a window
- **THEN** the window keeps the focus, and clicks beside the dial reach what is below

#### Scenario: Full screen
- **WHEN** the dial opens while a window fills the whole screen and no settings window is open
- **THEN** the dial is above that window

#### Scenario: Screen removed
- **WHEN** the screen with the picture is switched off or unplugged while the dial is on
- **THEN** the picture appears on another screen, or as soon as there is one again

#### Scenario: Dial off
- **WHEN** the dial switches off or odial stops
- **THEN** the picture disappears

### Requirement: Dragging
The user SHALL be able to drag the dial with the left mouse button. It SHALL stay completely in the area of its screen that panels leave free, and SHALL appear at the same place from then on. A press without a movement SHALL be a click.

#### Scenario: Drag
- **WHEN** the user presses the left button on the dial, moves the mouse and releases the button
- **THEN** the dial follows the mouse and stays there, and the settings do not open

#### Scenario: Later
- **WHEN** the dial has been dragged and the computer is restarted
- **THEN** the dial appears where it was dragged to

#### Scenario: Edge
- **WHEN** the user drags the dial beyond the edge of the screen
- **THEN** it stops at the edge

#### Scenario: Dial goes off during a drag
- **WHEN** the dial is switched off or closed while the user drags it, and then appears again
- **THEN** it is where it was last, and does not follow the mouse

#### Scenario: Settings on top
- **WHEN** a click opens the settings and their window covers the dial
- **THEN** the dial stays at its place, and can be dragged by any part that is not covered

#### Scenario: Smaller screen
- **WHEN** the remembered place is outside the screen
- **THEN** the dial appears at the nearest place inside
