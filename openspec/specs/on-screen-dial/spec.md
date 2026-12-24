# on-screen-dial Specification

## Purpose

Shows on the screen what the dial is doing, so that its menu can be used without looking at the touchpad.

## Requirements

### Requirement: Picture
While the dial is on, the system SHALL show a ring with a centre. A menu SHALL show one segment per slice, clockwise from the top, with the icon of its function, or its title if there is no usable icon; the selected segment SHALL stand out and its title SHALL be in the centre. An open function SHALL show its title, its value with the unit, and the value as a progress ring if it is a number. A pressed centre SHALL stand out.

#### Scenario: Menu
- **WHEN** a menu has 3 functions on 4 slices and the second is selected
- **THEN** there are 4 segments, the one at the lower right stands out, and the centre shows the second title

#### Scenario: Value
- **WHEN** the open function has the value 40 and the unit %
- **THEN** the centre shows "40%" and 40 hundredths of the ring are filled, clockwise from the top

#### Scenario: Value outside the range
- **WHEN** the value is above 100 or is not a number
- **THEN** the ring is full or empty, and the centre shows the value as it is

#### Scenario: Special characters
- **WHEN** a title contains characters such as `<` or `&`
- **THEN** they are shown as they are

#### Scenario: Unusable icon
- **WHEN** an icon file is missing, broken, empty, larger than 64 KiB or not an SVG, or only shows a picture
- **THEN** the title is shown in its place, and no other file is read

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

### Requirement: Receiving
The system SHALL listen on a socket in the user's runtime directory and SHALL ignore messages that it cannot read. Of several waiting messages it SHALL show the last. It SHALL NOT take the socket from a display that is running.

#### Scenario: Socket left behind
- **WHEN** an earlier display was killed and left its socket
- **THEN** the new one replaces it

#### Scenario: Second display
- **WHEN** a display is already running
- **THEN** the second one ends with status 2, and the first keeps working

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

### Requirement: Memory
On a system with fontconfig, the display SHALL use less than 10 MB of memory that it does not share with other programs, however many fonts are installed.

#### Scenario: Many fonts
- **WHEN** thousands of fonts are installed and the dial has been shown
- **THEN** the display uses less than 10 MB

#### Scenario: Other scripts
- **WHEN** a title contains characters that the usual font does not have
- **THEN** they are shown in another installed font that has them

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

### Requirement: Reloading the position
On the user signal 1 (`SIGUSR1`) the display SHALL read its configuration again and use the new position from the next time the dial appears. A place that the dial was dragged to SHALL still come first. If the configuration cannot be used, the display SHALL keep the old position and log the problem.

#### Scenario: New position
- **WHEN** the position is changed to `bottom-right`, the display is reloaded and the dial opens
- **THEN** the dial appears at the bottom right

#### Scenario: Dragged before
- **WHEN** the dial has been dragged and the display is reloaded with another position
- **THEN** the dial stays where it was dragged to

#### Scenario: Mistake in the file
- **WHEN** the configuration is invalid and the display is reloaded
- **THEN** the display keeps running with the old position
