## ADDED Requirements

### Requirement: Styles
The display SHALL draw the dial in the configured style. In every style a menu, the selected part, an open function with its value, and a pressed centre SHALL be told apart, and the functions SHALL be at the same angles. A reload SHALL apply another style at once, also to a dial on the screen.

#### Scenario: Another style while the dial is shown
- **WHEN** the dial is on the screen and the user saves another style
- **THEN** the dial changes its look and stays open

#### Scenario: Readable text
- **WHEN** a title is shown in the centre, or in a selected part without an icon, in any style with fixed colours
- **THEN** its contrast to what is directly behind it is at least 4.5 to 1

### Requirement: Dusk style
The style `dusk` SHALL have a raised centre with a colour gradient, a rim and a shadow on the ring, parts of the ring in slightly different shades, and one warm colour for the selected part and the title. A mark at the edge of the centre SHALL point to the selected part.

#### Scenario: Selection
- **WHEN** the second of 4 parts is selected
- **THEN** that part has the warm colour with a dark icon, and the mark is at the edge of the centre towards the middle of that part

#### Scenario: Empty parts
- **WHEN** a menu has 3 functions on 4 parts
- **THEN** the empty part is darker than the others

### Requirement: KDE colours style
The style `kde` SHALL use the colours of the user's KDE colour scheme as they are when the display starts or is reloaded, and the light Breeze colours if they cannot be read.

#### Scenario: Dark scheme
- **WHEN** the user has chosen a dark colour scheme in KDE
- **THEN** the dial has the dark background, the text and the selection colour of that scheme

### Requirement: Compact size
In the size `compact` the dial SHALL take two thirds of the normal width and height, in every style. Clicks beside its circle SHALL reach what is below, and dragging SHALL keep it in the free area, as in the normal size.

#### Scenario: Click beside it
- **WHEN** the size is `compact` and the user clicks where only the larger dial would be
- **THEN** the click reaches the window below

#### Scenario: Change of size at the edge
- **WHEN** the compact dial is in a corner of the screen and the user chooses the normal size
- **THEN** the dial is completely in the free area

### Requirement: Minimal style
The style `minimal` SHALL show a thin ring with the icons and the title, and no filled background except a half-transparent dark label behind the title and the value in the centre. Text and icons SHALL have an outline or shadow, so that they can be read on light and on dark windows.

#### Scenario: On a white window
- **WHEN** a white window is behind the dial
- **THEN** the title and the icons can be seen, and between them the window

#### Scenario: Nothing selected
- **WHEN** no title is shown in the centre
- **THEN** there is no label either
