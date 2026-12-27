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

#### Scenario: Full screen with the settings behind
- **WHEN** a settings window is open on KDE Plasma, and the dial opens while another window is active and fills the whole screen
- **THEN** the dial is above that window

#### Scenario: Screen removed
- **WHEN** the screen with the picture is switched off or unplugged while the dial is on
- **THEN** the picture appears on another screen, or as soon as there is one again

#### Scenario: Dial off
- **WHEN** the dial switches off or odial stops
- **THEN** the picture disappears

### Requirement: Receiving
The system SHALL listen for messages of its own user, on Linux on a socket in the user's runtime directory, and SHALL ignore messages that it cannot read. Of several waiting messages it SHALL show the last. It SHALL NOT take the place of a display that is running.

#### Scenario: Socket left behind
- **WHEN** an earlier display was killed and left its socket
- **THEN** the new one replaces it

#### Scenario: Second display
- **WHEN** a display is already running
- **THEN** the second one ends with status 2, and the first keeps working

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

### Requirement: Switched off picture
While `show` is false, the display SHALL NOT put anything on the screen, and the dial on the touchpad SHALL work as without a display. A reload SHALL apply a change of `show` at once.

#### Scenario: Off
- **WHEN** `show` is false and the user switches the dial on and turns it
- **THEN** the light is on and the function's actions run, but nothing appears on the screen

#### Scenario: Switched off while it is shown
- **WHEN** the dial is on the screen and the user saves with it switched off
- **THEN** it leaves the screen, and the light stays on

#### Scenario: Switched on again
- **WHEN** the user saves with it switched on again and touches the ring
- **THEN** the dial appears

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
On Linux, the style `kde` SHALL use the colours of the user's KDE colour scheme as they are when the display starts or is reloaded, and the light Breeze colours if they cannot be read.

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
The style `minimal` SHALL show a thin ring with the icons and the title, and no filled background except a half-transparent dark label behind the texts in the centre. Text and icons SHALL have an outline or shadow, so that they can be read on light and on dark windows.

#### Scenario: On a white window
- **WHEN** a white window is behind the dial
- **THEN** the title and the icons can be seen, and between them the window

#### Scenario: Nothing selected
- **WHEN** nothing is selected and no function has a key
- **THEN** there is no label either

### Requirement: Windows colours style
On Windows, the style `windows` SHALL use the light or dark mode for apps, the accent colour in the shade that Windows gives its own controls in that mode, and the font of Windows, with the flat surfaces, thin lines and soft shadow of Windows 11. A change of these in the settings of Windows, or a contrast theme there, SHALL apply to a running display. The style SHALL NOT use logos or copied graphics of Microsoft.

#### Scenario: Dark mode
- **WHEN** Windows is in dark mode for apps and the dial opens
- **THEN** the dial is dark, and the selected part has the accent colour in the lighter shade that Windows uses there

#### Scenario: Changed while running
- **WHEN** the user chooses another accent colour in Windows
- **THEN** the dial has it the next time it appears, without restarting anything

#### Scenario: Light accent colour
- **WHEN** the accent colour is very light or very dark
- **THEN** texts on it still have a contrast of at least 4.5 to 1

#### Scenario: Contrast theme
- **WHEN** a contrast theme of Windows is on
- **THEN** background, text and selected part have the colours that the theme has for them

### Requirement: Sharp picture on Windows
On Windows, the dial SHALL be drawn for the scale of its screen, also if that is not a whole number.

#### Scenario: Two screens
- **WHEN** the built-in screen has 150 %, another one has 100 %, and the dial appears in the normal size on each of them
- **THEN** its picture is 354 pixels wide on the first and 236 on the second, and Windows does not stretch it

### Requirement: Screen of the dial on Windows
On Windows, the dial SHALL appear on the screen of the active window, or else on the main screen, in the area that the taskbar leaves free. It SHALL NOT appear in the taskbar or among the windows of Alt + Tab.

#### Scenario: Second screen
- **WHEN** the active window is on the second screen and the dial opens
- **THEN** the dial is on the second screen

#### Scenario: Only the desktop
- **WHEN** no window is active, or only the desktop, and the dial opens
- **THEN** the dial is on the main screen

#### Scenario: Switching windows
- **WHEN** the dial is on the screen and the user presses Alt + Tab
- **THEN** the dial is not in the list

### Requirement: Texts in the middle
The title and the value of an open function SHALL be in the middle of the dial together, in every style and size.

#### Scenario: Volume
- **WHEN** the volume is open and is 42 %
- **THEN** there is about as much room above "Volume" as below "42%"

### Requirement: Keys in the centre
The centre of a menu with nothing selected SHALL list the keys that the message names, each after the title of its function, below "Hold and turn". Below the title of a selected function SHALL be "or hold" with its key. An open function SHALL show no key, also while a held key uses it. Keys SHALL look like those of a keyboard. All of it SHALL fit into the centre and be readable in every style and size.

#### Scenario: One key
- **WHEN** the menu opens and only Volume has a key, Shift
- **THEN** the centre shows "Hold and turn" and below it Volume and after it the key Shift

#### Scenario: A title of two or three words
- **WHEN** Ctrl has a function with a title that is a little too wide for the centre
- **THEN** all titles of the list get smaller, to the same size, and none is shortened

#### Scenario: Three keys with long titles
- **WHEN** Shift, Ctrl and Alt each have a function with a title of 40 letters
- **THEN** the centre lists all three, the titles end with "…", and nothing reaches the ring

#### Scenario: Three keys in the compact size
- **WHEN** the dial is compact and Shift, Ctrl and Alt each have a function
- **THEN** the centre lists all three without "Hold and turn", which has no room there, and with letters as large as for two keys

#### Scenario: Selected
- **WHEN** Volume is selected in the menu and has the key Shift
- **THEN** the centre shows Volume, and below it "or hold" and the key Shift

#### Scenario: Held
- **WHEN** Shift is held and changes the volume to 42 %
- **THEN** the centre shows Volume and 42%, exactly as if Volume was opened by the menu

#### Scenario: No keys
- **WHEN** a message names no key, such as one of an earlier version of odial
- **THEN** the picture is exactly as without this feature
