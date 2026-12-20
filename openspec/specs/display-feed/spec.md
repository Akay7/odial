# display-feed Specification

## Purpose

Tells `odial-display`, a separate program, what to draw on the screen.

## Requirements

### Requirement: Messages
The system SHALL describe the complete picture in each JSON datagram to `odial-display.sock` in the user's runtime directory: whether the dial is on, and the menu, the open function or the pressed centre. A selection SHALL be sent as its number. A message SHALL NOT be longer than 16 KiB.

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
The system SHALL send at most one message every 50 milliseconds and only the latest state. If the display cannot take it, the system SHALL try again until it can.

#### Scenario: Fast rotation
- **WHEN** many steps happen within 50 milliseconds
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
- **WHEN** the dial is switched on
- **THEN** nothing appears on the screen until the dial opens

#### Scenario: Unused
- **WHEN** the dial hides because it has not been touched
- **THEN** the display is told the same as when it is switched off

### Requirement: Touches in messages
While the dial is open, each message SHALL carry a number that changes whenever the user does something on the dial, and stays the same when only the active window or a value has changed.

#### Scenario: Same place again
- **WHEN** a finger lands on the open dial without changing anything, such as on the selected slice
- **THEN** a message with a new number is sent

#### Scenario: Another window
- **WHEN** the dial is open and a window with another menu becomes active
- **THEN** the message with the new menu has the same number as the one before
