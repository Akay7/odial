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
The picture SHALL be above other windows, SHALL NOT take the keyboard focus, and SHALL let mouse clicks through. It SHALL only exist while the dial is on.

#### Scenario: Dial used while typing
- **WHEN** the dial switches on while the user types in a window
- **THEN** the window keeps the focus, and clicks on the picture reach what is below it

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
