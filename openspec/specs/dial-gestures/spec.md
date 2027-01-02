# dial-gestures Specification

## Purpose

Defines how single-finger touches on the touchpad operate the dial, and what the dial asks the rest of the system to do.

## Requirements

### Requirement: Idle switch-off
Unless the touchpad driver of ASUS switches the dial, as `asus-dial` describes, the system SHALL switch the dial off when no finger has touched for the idle timeout, if one is configured and no settings window keeps the dial. A touch in progress SHALL prevent it.

#### Scenario: Idle
- **WHEN** the idle timeout passes after the last finger lifted
- **THEN** the dial switches off

#### Scenario: Finger resting
- **WHEN** a finger stays on the touchpad longer than the idle timeout
- **THEN** the dial stays on

### Requirement: Using the dial
While the dial is on, a touch that starts inside its circle SHALL operate it and the pointer SHALL be held until that touch ends or is cancelled. Touches that start elsewhere, or while the dial is off, SHALL do neither.

#### Scenario: Touch on the dial
- **WHEN** the dial is on and a finger touches the ring and lifts
- **THEN** the pointer is held at the touch and released at the lift

#### Scenario: Pointer crosses the dial
- **WHEN** a touch starts outside the dial and moves over it
- **THEN** the pointer is not held and no action runs

#### Scenario: Dial off
- **WHEN** the dial is off and a finger circles on it
- **THEN** nothing happens

### Requirement: Rotation
With an active function, each time the finger has turned by the function's threshold the system SHALL run its clockwise or counterclockwise action. Leftover degrees SHALL carry over within a touch. Turning back SHALL first undo the collected degrees.

#### Scenario: Steps
- **WHEN** the threshold is 30 degrees and the finger turns 75 degrees clockwise
- **THEN** the clockwise action runs twice, and 15 more degrees run it a third time

#### Scenario: Across the top
- **WHEN** the finger passes the top of the dial in either direction
- **THEN** rotation continues without a jump

#### Scenario: Through the centre
- **WHEN** the finger crosses the centre button during a rotation, however fast
- **THEN** the angle change across the centre is not counted, and degrees collected before it are kept

#### Scenario: Outside the ring
- **WHEN** the finger drifts outside the circle during a rotation
- **THEN** rotation continues

### Requirement: Function menu
With several functions, or a single one that has only a press action, the dial SHALL show a menu: the ring SHALL be divided clockwise from the top into equal slices, at least as many as configured. Touching a slice SHALL select its function, or none if the slice is empty. The selection SHALL remain after the finger lifts, and SHALL return to the earlier one if another finger joins.

#### Scenario: Select
- **WHEN** there are 3 functions and 4 slices and the finger touches the second slice
- **THEN** the second function is selected and no action runs

#### Scenario: Empty slice
- **WHEN** the finger moves to the fourth slice
- **THEN** no function is selected

### Requirement: Centre press
A touch that starts and ends on the centre button within a second SHALL be a press and go one step. A closed dial opens. A menu opens the selected function, or runs its press action if it has one, after which nothing is selected; without a selection it closes the dial, or goes back to the main menu from a group. An open function goes back to the menu, with nothing selected. A single function that can be turned runs its press action, if any, and closes the dial. The dial SHALL stay switched on.

#### Scenario: Open and close
- **WHEN** a function is selected and the centre is pressed
- **THEN** rotation runs that function's actions until the centre is pressed again, which shows the menu with nothing selected

#### Scenario: Out of a function
- **WHEN** the centre is pressed twice while a function is open
- **THEN** the first press shows the menu, and the second closes the dial

#### Scenario: Press action
- **WHEN** the selected function has a press action and the centre is pressed
- **THEN** the action runs, and the menu stays with nothing selected, so that the next press closes the dial

#### Scenario: Wobble
- **WHEN** the finger drifts slightly over the edge of the button during a press
- **THEN** it is still a press

#### Scenario: Not a press
- **WHEN** the finger clearly leaves the button before lifting, slides onto it from the ring, or is joined by another finger
- **THEN** it is not a press

#### Scenario: Nothing selected
- **WHEN** the centre is pressed in a menu without a selection
- **THEN** nothing runs, and the dial closes

#### Scenario: Single press function
- **WHEN** the only function has just a press action, and the centre of the closed dial is pressed twice
- **THEN** the dial opens and closes, and the action does not run unless the function was selected on the ring in between

### Requirement: Changing profile
When the functions change, the system SHALL drop the selection and any open function. A touch in progress SHALL stop operating the dial, and the pointer SHALL stay held until it ends. An identical profile SHALL change nothing.

#### Scenario: Window changes during a rotation
- **WHEN** another window with other functions becomes active while the finger is turning
- **THEN** no further action runs until a new touch

### Requirement: Switching off cleanly
Switching the dial off for any reason SHALL release the pointer if it is held, SHALL end a press without running it, and SHALL forget the selection and any open function.

#### Scenario: Driver stops during a rotation
- **WHEN** the driver shuts down while a finger is turning
- **THEN** the pointer is released and the dial switches off

### Requirement: Switching by a swipe
Unless the touchpad driver of ASUS switches the dial, as `asus-dial` describes, the system SHALL switch the dial on or off when a touch that started on the corner icon covers a fifth of the way to the centre of the touchpad within one second, at no more than 30 degrees from that direction and at least 12 degrees below the horizontal. The rest of that touch SHALL do nothing. No other gesture SHALL switch the dial.

#### Scenario: Swipe to the centre
- **WHEN** a finger goes quickly from the icon to the centre of the touchpad
- **THEN** the dial switches on, and the same swipe later switches it off

#### Scenario: Swipe on to the dial
- **WHEN** the swipe goes on until it reaches the dial
- **THEN** the dial has switched once, and nothing is selected

#### Scenario: Other movements
- **WHEN** a finger leaves the icon along the top or the right edge, turns back early, takes longer than a second, is joined by another finger, or comes from elsewhere
- **THEN** nothing is switched

#### Scenario: Finger resting on the icon
- **WHEN** a finger stays on the icon, however long, and lifts
- **THEN** nothing is switched

### Requirement: Opening and closing the dial
Switching on SHALL leave the dial closed, unless a swipe has done it. A closed dial SHALL open when the centre is pressed, without a selection, or when a finger touches the ring or reaches it from the centre; such a touch of the ring SHALL already select or turn. If a second finger joins one of these touches, the dial SHALL close again. Closing SHALL forget the selection and the open function, and SHALL leave the dial switched on.

#### Scenario: Only switched on
- **WHEN** the dial is on because that of the touchpad driver was when odial started or the screen was unlocked, and no finger has touched it yet
- **THEN** it is closed

#### Scenario: Opened with the centre
- **WHEN** the centre of a closed dial is pressed
- **THEN** the dial opens and shows its functions, with nothing selected and nothing run

#### Scenario: First touch
- **WHEN** a finger touches the second slice of a closed dial
- **THEN** the dial opens with the second function selected

#### Scenario: Single function
- **WHEN** there is one function, which can be turned, and a finger turns on the closed dial
- **THEN** the dial opens and the function's actions run

#### Scenario: Two-finger scrolling
- **WHEN** one finger lands on the ring of a closed dial and a second one follows
- **THEN** the dial is closed again

### Requirement: Hiding when unused
Unless it is switched off in the configuration, the system SHALL take the dial off the screen when no finger has touched the dial for the configured time and no settings window keeps the dial. Touches elsewhere SHALL NOT postpone this, and a finger on the dial SHALL prevent it. The dial SHALL stay switched on.

#### Scenario: Working with the pointer
- **WHEN** the dial is open and the user keeps moving the pointer with the touchpad
- **THEN** the dial still disappears

#### Scenario: Finger resting on the dial
- **WHEN** a finger stays on the dial longer than that time
- **THEN** the dial stays on the screen, and the time starts when the finger lifts

#### Scenario: Idle later
- **WHEN** the dial has hidden and the idle timeout passes
- **THEN** the dial switches off

### Requirement: Hidden dial
A hidden dial SHALL behave like a closed one, except that it keeps an open function and shows it again when it opens. The centre SHALL lead back from a function with `show = false` at once, because showing it again would change nothing on the screen. If a second finger joins the touch that brought it back, it SHALL hide again and still keep that function.

#### Scenario: Menu
- **WHEN** a function is selected in the menu and the dial hides
- **THEN** pressing the centre shows the menu with nothing selected

#### Scenario: Open function
- **WHEN** the dial hides while a function is open, and a finger then turns on the ring
- **THEN** the dial appears with that function, and its actions run

#### Scenario: Centre of a hidden function
- **WHEN** the dial hides while a function is open, and the centre is pressed
- **THEN** the dial shows that function, and nothing else happens

#### Scenario: Centre of a hidden function without the picture
- **WHEN** the dial hides while a function with `show = false` is open, and the centre is pressed
- **THEN** the dial shows the menu

### Requirement: Groups
A press on a selected group SHALL show a menu of the group's functions with nothing selected. That menu SHALL work like the main one, even if it has only one function. An open function of a group SHALL go back to the group. Closing the dial, switching it off and another profile SHALL forget the group, and so SHALL hiding, unless a function of the group is open.

#### Scenario: In and out
- **WHEN** a group is selected and the centre is pressed, a function of the group is selected, opened and turned, and the centre is then pressed three times
- **THEN** that function's actions run, and the presses show the group, show the main menu and close the dial

#### Scenario: Program in a group
- **WHEN** a function with a press action is selected in a group and the centre is pressed
- **THEN** the action runs, and the group stays with nothing selected

#### Scenario: One function
- **WHEN** a group has a single function, which can be turned, and the group is opened
- **THEN** turning only selects it, until the centre opens it

#### Scenario: Hidden
- **WHEN** the dial hides while a group is shown and no function is open
- **THEN** it shows the main menu when it opens again

#### Scenario: Hidden with a function open
- **WHEN** the dial hides while a function of a group is open
- **THEN** the next touch of the ring goes on turning that function

### Requirement: Staying while the settings are open
While a settings window of the user is open and not known to be hidden, however it was opened, the system SHALL NOT hide the dial or switch it off because it is unused. When the last one closes, the dial SHALL stay for at most the configured times from then on, unless it is used. When the last one is hidden, it SHALL stay for exactly these times. Closing the dial with the centre and switching it off at the corner icon SHALL work as always.

#### Scenario: Working in the settings
- **WHEN** the dial is on the screen and the user works in the settings window for ten minutes without touching the dial
- **THEN** the dial is still on the screen

#### Scenario: Settings closed
- **WHEN** the settings window closes and the dial is not touched
- **THEN** the dial hides within `hide_after`, and switches off within the idle timeout

#### Scenario: Settings minimised
- **WHEN** the dial is on the screen, the user minimises the settings window and does not touch the dial
- **THEN** the dial hides `hide_after` later, or stays if that is 0

#### Scenario: Settings shown again
- **WHEN** the settings window is shown again and the dial opens
- **THEN** the dial stays on the screen

#### Scenario: Settings beside the program
- **WHEN** another window is active, and the settings window is beside or behind it
- **THEN** the dial stays on the screen

#### Scenario: Closed by the user
- **WHEN** the settings window is open and the user closes the dial with the centre
- **THEN** the dial leaves the screen and stays away until it is touched

#### Scenario: Dial not on the screen
- **WHEN** the settings are opened from the program menu while the dial is closed or off
- **THEN** the dial stays closed or off

### Requirement: Holding the centre
While the dial is on and not left to Windows, a touch that started on the centre button and has stayed on it for a second SHALL open the settings, without waiting for the lift. It SHALL NOT be a press, and SHALL leave the dial, its selection and an open function as they are. The rest of that touch SHALL do nothing, and the pointer SHALL be held until it ends.

#### Scenario: Hold
- **WHEN** a finger rests on the centre for a second without any further touchpad event
- **THEN** the settings open once, and nothing happens when the finger lifts

#### Scenario: Function selected
- **WHEN** a function with a press action is selected in the menu, and the finger holds the centre
- **THEN** the settings open, the action does not run, and the function is still selected

#### Scenario: Closed dial
- **WHEN** the dial is on but closed, and the finger holds the centre
- **THEN** the settings open, and the dial stays closed

#### Scenario: Not a hold
- **WHEN** the finger clearly leaves the centre within the second, slides onto it from the ring, or is joined by another finger
- **THEN** the settings do not open

#### Scenario: Dial off
- **WHEN** the dial is off and a finger holds the place of the centre
- **THEN** nothing happens

### Requirement: Appearing with the swipe
A swipe that switches the dial on SHALL also open it, with nothing selected. A second finger that joins the rest of that touch SHALL NOT close it.

#### Scenario: Switched on by a swipe
- **WHEN** a swipe has switched the dial on
- **THEN** the dial is open and shows its functions, and hides if nobody touches it for the configured time

#### Scenario: Second finger
- **WHEN** another finger touches while the finger of the swipe is still down
- **THEN** the dial stays open

### Requirement: Turning with a held key
While the dial is on and exactly one of Shift, Ctrl and Alt is held, turning on the ring SHALL use the function that has this key, with its own threshold, whatever the dial shows. The dial SHALL then show this function as if it was open, and the menu SHALL select nothing. If no function has the held key, or if several keys are held, the dial SHALL work as without them.

#### Scenario: From the menu
- **WHEN** the menu is on the screen, Volume has the key Shift, and the user holds Shift and turns
- **THEN** the volume changes, the dial shows Volume with its value, and nothing is selected in the menu

#### Scenario: From another function
- **WHEN** Scroll is open, and the user holds Shift and turns
- **THEN** the volume changes instead

#### Scenario: Closed dial
- **WHEN** the dial is on but closed, and the user holds Shift and turns
- **THEN** the dial appears with Volume, and the volume changes from the first step on

#### Scenario: Pressed during a touch
- **WHEN** the finger already turns Scroll and the user then presses Shift
- **THEN** the next steps change the volume, and degrees collected for Scroll do not count for it

#### Scenario: Two keys
- **WHEN** the user holds Ctrl and Shift, and only Shift has a function
- **THEN** the dial works as without a key

### Requirement: Letting the key go
When the key is released, the dial SHALL show again what it showed before the key was used, and SHALL leave the screen if it was closed. The rest of the touch SHALL do nothing without a key. A dial that has been shown for a key SHALL hide after the usual time without a touch, also while the key is still held.

#### Scenario: Back to the menu
- **WHEN** the user has turned with Shift over a menu with a selected function, and releases Shift
- **THEN** the menu is back with the same selection

#### Scenario: Finger still on the ring
- **WHEN** Shift is released before the finger, and the finger goes on turning
- **THEN** nothing is selected and no action runs until the next touch

#### Scenario: Finger first
- **WHEN** the finger lifts and touches the ring again while Shift is held all the time
- **THEN** the function for Shift stays on the screen and goes on

### Requirement: Which menu has the function
The function for a key SHALL come from the menu of the active application, including its groups. If none there has the key, it SHALL come from the menu for all other applications.

#### Scenario: Application without the key
- **WHEN** Volume in the menu for all other applications has the key Shift, and an application with its own menu without this key is active
- **THEN** holding Shift and turning changes the volume there, too

#### Scenario: Application with the key
- **WHEN** Zoom in the menu of the active application has the key Shift as well
- **THEN** holding Shift and turning uses Zoom

### Requirement: Centre with a held key
The centre SHALL work as without a key, and on what the dial showed before the key was used.

#### Scenario: Press
- **WHEN** a function is selected in the menu, and the user presses the centre while holding Shift
- **THEN** the selected function opens

### Requirement: App with the dial of Windows
While the active app has `windows_dial = true` and the touchpad driver switches the dial, a touch of the dial SHALL only hold the pointer. It SHALL NOT select, run or press anything, use a held key or a radial menu, or open the settings, and the dial SHALL NOT be on the screen. If the driver does not switch the dial, the setting SHALL change nothing.

#### Scenario: Turning and pressing
- **WHEN** the user turns the ring and presses the centre in such an app
- **THEN** odial only keeps the pointer still

#### Scenario: Holding the centre
- **WHEN** the user holds the centre for a second in such an app
- **THEN** the settings of odial do not open

#### Scenario: Going there and back
- **WHEN** the dial is on the screen, the user goes to such an app and then to another one
- **THEN** the dial leaves the screen, and is there again with the menu of the other app

#### Scenario: During a touch
- **WHEN** such an app comes to the front while a finger turns, presses the centre or holds a radial menu open
- **THEN** that ends, the button of the radial menu is released, and the rest of the touch does nothing

#### Scenario: Without the driver of ASUS
- **WHEN** nobody but odial switches the dial, as on Linux
- **THEN** the dial uses the functions of the app
