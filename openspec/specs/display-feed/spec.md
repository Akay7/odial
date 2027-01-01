# display-feed Specification

## Purpose

Tells `odial-display`, a separate program, what to draw on the screen.

## Requirements

### Requirement: Messages
The system SHALL describe the complete picture in each JSON message to the display, on Linux as a datagram to `odial-display.sock` in the user's runtime directory: whether the dial is on, and the menu, the open function or the pressed centre. A selection SHALL be sent as its number. A message SHALL NOT be longer than 16 KiB.

#### Scenario: Menu
- **WHEN** the dial shows a menu of 3 functions on 4 slices with the second selected
- **THEN** the message has 4 titles and 4 icons, the last ones empty, and the second as the selection

#### Scenario: Centre released
- **WHEN** the centre is released
- **THEN** the menu or function shown before the press is sent again

#### Scenario: Large menu
- **WHEN** a menu has too many or too long titles for one message
- **THEN** icons are left out and titles are shortened, and the display still shows the right selection, even if titles have become equal

#### Scenario: Two accounts
- **WHEN** two accounts are logged in and each has a display
- **THEN** each odial reaches the display of its own account

#### Scenario: Group
- **WHEN** the dial shows a group of 2 functions on 4 slices
- **THEN** the message has the titles and icons of these functions, the last two empty, like a menu

### Requirement: Pace
The system SHALL send at most one message every 12 milliseconds and only the latest state. If the display cannot take it, the system SHALL try again until it can.

#### Scenario: Fast rotation
- **WHEN** many steps happen within 12 milliseconds
- **THEN** one message shows the result

#### Scenario: Display stalls
- **WHEN** the display stops reading for a while and the dial switches off meanwhile
- **THEN** the dial keeps working, and the display learns that it is off once it reads again

#### Scenario: Driver stops
- **WHEN** the driver stops
- **THEN** the display is told that the dial is off

### Requirement: Current values
If the open function has a value command, the message SHALL contain its output and the function's unit. A command that takes longer than half a second SHALL be stopped with everything it started.

#### Scenario: Volume
- **WHEN** the volume function is turned and its command prints 40
- **THEN** the display receives the value 40 with the unit %

#### Scenario: Command fails or hangs
- **WHEN** the value command fails or takes too long
- **THEN** the message is sent without a value

### Requirement: No display
The system SHALL work without a display program and SHALL NOT run value commands for it.

#### Scenario: Nobody listens
- **WHEN** no program listens, even if one has left its socket behind
- **THEN** the dial works and no value command runs

### Requirement: Own display only
The system SHALL only send messages to a socket that belongs to its own user.

#### Scenario: Another account's display
- **WHEN** the socket belongs to another user
- **THEN** nothing is sent, and the dial works as without a display

### Requirement: Closed dial
While the dial is switched on but closed or hidden, the system SHALL tell the display the same as when it is off, and SHALL NOT run value commands.

#### Scenario: Switched on
- **WHEN** the dial is switched on without a swipe, as at the start of odial
- **THEN** nothing appears on the screen until the dial opens

#### Scenario: Unused
- **WHEN** the dial hides because it has not been touched
- **THEN** the display is told the same as when it is switched off

### Requirement: Applications without the picture
While the active application has `show = false`, odial SHALL tell the display that nothing is to be shown, and SHALL NOT read any values for it.

#### Scenario: Turning in a game
- **WHEN** the active application has `show = false`, and the user turns the dial
- **THEN** the action happens, and nothing appears on the screen

#### Scenario: Another application
- **WHEN** the user changes to an application that shows the dial and uses it
- **THEN** the dial appears

### Requirement: Window in front
On KDE Plasma, every message that shows the dial SHALL also tell whether another window than the settings is the active one, and a change of that SHALL be sent like a change of the picture. Without a report from the desktop, the message SHALL leave it out.

#### Scenario: Back to the game
- **WHEN** the dial is on the screen, and the user changes from the settings to a game
- **THEN** the display is told that another window is active

#### Scenario: Older display
- **WHEN** the display does not know this part of the message
- **THEN** it shows the dial as before

### Requirement: Own programs only on Windows
On Windows, the programs of odial SHALL only talk to those of the same user in the same session, and not to those of this user that Windows trusts less than usual programs. Before one of them sends anything to another, it SHALL check that the other one belongs to its own user.

#### Scenario: Another account
- **WHEN** another account offers a display under the same name
- **THEN** odial does not send anything to it

#### Scenario: Part of a browser
- **WHEN** a program that runs with low integrity tries to connect, even only to read
- **THEN** Windows refuses it

#### Scenario: Two accounts signed in
- **WHEN** two accounts are signed in and both run odial
- **THEN** each odial reaches its own display and settings window

### Requirement: Values without a program
On Windows, the system SHALL answer the value commands `odial --value volume` and `odial --value brightness` itself instead of running them. It SHALL show such a value without a pause, and SHALL read it again for 0.2 seconds after the last change, so that the last picture has the value that Windows has in the end. For a second after it has set the brightness, the value SHALL be the one that it has set.

#### Scenario: One step
- **WHEN** the volume function is open and the finger turns by one step
- **THEN** a picture is sent at once, and more follow until Windows has acted on the step

#### Scenario: Turning the brightness
- **WHEN** the finger turns the brightness steadily down, and Windows still tells older values while the screen changes
- **THEN** the pictures have the values that odial has set, and none goes back up

#### Scenario: More than that in the command
- **WHEN** a value command has anything besides these words, such as `odial --value volume & echo`
- **THEN** it is run like any other command

### Requirement: Keys of functions
The message for a menu with nothing selected SHALL name each key that has a function, with its title, in the order Shift, Ctrl, Alt, also for functions in groups and in the menu for all other applications. For a selected function with a key, the message SHALL name that key. The message for an open function SHALL name none, also while a held key uses it. While the desktop does not tell which keys are held, no message SHALL name a key.

#### Scenario: Menu opens
- **WHEN** Undo has the key Ctrl, Volume the key Shift, and the menu opens with nothing selected
- **THEN** the message names Shift with Volume, then Ctrl with Undo

#### Scenario: Selected function
- **WHEN** Volume has the key Shift, and the user selects it in the menu
- **THEN** the message names Shift for it, and with Scroll selected, which has no key, it names none

#### Scenario: Held key
- **WHEN** the user holds Shift and turns
- **THEN** the message for Volume names no key, like that for Volume opened from the menu

#### Scenario: Older desktop
- **WHEN** the desktop is a KDE Plasma older than 6.6, and Volume has the key Shift
- **THEN** no message names a key

#### Scenario: Key of all other applications
- **WHEN** Volume in the menu for all other applications has the key Shift, and an application with its own menu without this key is active
- **THEN** its menu names Shift with Volume, too

### Requirement: Functions without the picture
While a function with `show = false` is open or used with a held key, odial SHALL tell the display that nothing is to be shown, and SHALL NOT read its value. The function itself SHALL work as others. For the menu, and for other functions, only `show` of the app and of the display SHALL count.

#### Scenario: Opened from the menu
- **WHEN** the user opens a function with `show = false` from the menu
- **THEN** the dial leaves the screen, and turning or pointing works

#### Scenario: Back to the menu
- **WHEN** the user then presses the centre
- **THEN** the menu is on the screen

#### Scenario: With a held key
- **WHEN** the menu is on the screen, and the user holds the key of a function with `show = false`, turns, and lets the key go
- **THEN** the dial is off the screen from the first turning until then, and shows the menu again
