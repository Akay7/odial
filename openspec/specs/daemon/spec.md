# daemon Specification

## Purpose

Runs the dial as one program that a user can start, check and stop without surprises.

## Requirements

### Requirement: Running the dial
The system SHALL react to touches, to time passing without touches and to the active window changing, and SHALL carry out the dial's effects in order.

#### Scenario: Time passes
- **WHEN** a finger rests on the corner icon for the activation time and no event arrives
- **THEN** the dial switches on

#### Scenario: Window changes
- **WHEN** an application with its own functions becomes active
- **THEN** the dial uses its functions

### Requirement: Stopping
On a termination, interrupt or hang-up signal, or when a device fails, the system SHALL release the pointer and switch the dial off before it ends. A failure SHALL be reported as an error.

#### Scenario: Stopped during a rotation
- **WHEN** the driver is stopped while a finger turns the dial
- **THEN** the pointer is released and the light goes off

#### Scenario: Touchpad disappears
- **WHEN** reading the touchpad fails
- **THEN** the dial is switched off and the program ends with an error, so that it can be started again

### Requirement: Missing parts
The system SHALL run without the light, the desktop connection or the on-screen dial, and SHALL log what is missing. It SHALL refuse to run without a supported touchpad or beside another instance.

#### Scenario: Second instance
- **WHEN** odial is already running
- **THEN** the second one ends with status 2 and the first keeps working

#### Scenario: Unknown touchpad
- **WHEN** there is no layout for the touchpad
- **THEN** the program ends with status 2 and an error that names the touchpad's id and the `[layout]` setting

### Requirement: Configuration file
The system SHALL read the file given with `--config`, or else `odial/config.toml` in the user's configuration directory, or else use the defaults. With `--check` it SHALL only validate the configuration. An unusable configuration SHALL end the program with status 2.

#### Scenario: No file
- **WHEN** the user has no configuration file
- **THEN** the defaults are used

#### Scenario: Named file missing
- **WHEN** the file given with `--config` does not exist
- **THEN** the program ends with status 2 and names the file

#### Scenario: Invalid file
- **WHEN** the configuration is invalid
- **THEN** the program ends with status 2 and names the file and the problem

### Requirement: Extra access
When the program file grants a group, the system SHALL use it only to open the devices, and SHALL give it up for good before it reads the configuration, connects to the desktop or starts a command. It SHALL then keep the user's other programs from taking the open devices, SHALL NOT log touches, and SHALL use the built-in layout if it knows the touchpad.

#### Scenario: Reading the configuration
- **WHEN** the configuration file is readable for the granted group but not for the user
- **THEN** odial cannot read it

#### Scenario: Commands
- **WHEN** the dial starts a command
- **THEN** the command has neither the group nor the open devices

#### Scenario: Configuration of another program
- **WHEN** another program of the user starts odial with a layout as large as the touchpad
- **THEN** the dial keeps its real size, so touches elsewhere stay unknown

#### Scenario: Started from the build directory
- **WHEN** the program file grants no group
- **THEN** odial works with the access that the user has

### Requirement: Several accounts
The system SHALL act only while a session of its own user is the active one at the screen. It SHALL learn that from the system's login manager and not from anything the user controls. When another user's session becomes active, it SHALL switch the dial off, release the pointer and ignore touches without logging them.

#### Scenario: Switching users
- **WHEN** the dial is on and another user's session comes to the screen
- **THEN** the dial switches off, and touches do nothing until the first user is back

#### Scenario: Started remotely
- **WHEN** a user starts odial over ssh while someone else is at the screen
- **THEN** it does nothing, not even to the light, and creates no input device

### Requirement: Asking before acting
The system SHALL ask the login manager immediately before it acts, and SHALL discard touches that waited for more than a second. If it cannot tell who is at the screen, it SHALL end with an error.

#### Scenario: Stopped and continued
- **WHEN** a user stops their odial, another user comes to the screen and touches the dial, and then the first odial goes on
- **THEN** it does nothing with these touches

#### Scenario: Login manager lost
- **WHEN** the connection to the login manager is lost
- **THEN** odial switches the dial off and ends with an error

### Requirement: Missing access
When the touchpad may not be opened, the error SHALL say that odial has to be set up once by an administrator.

#### Scenario: Run from a copy
- **WHEN** a copy of the program that grants no group is started and the user has no access to the touchpad
- **THEN** it ends with status 2 and an error that points to the setup

#### Scenario: Access is late
- **WHEN** the installed odial may not open the touchpad yet, because the device has just come back
- **THEN** it ends with status 1, so that it is started again

### Requirement: Reloading the configuration
On the user signal 1 (`SIGUSR1`) the system SHALL read its configuration again, from the same place as at the start, and use all of it without ending or switching the dial off. Functions SHALL change in the same way as when another window becomes active.

#### Scenario: Changed menu
- **WHEN** the dial is on, a function is added to the menu of the active window and odial is reloaded
- **THEN** the dial stays on and its menu has the new function

#### Scenario: Unchanged menu
- **WHEN** a finger turns the open function, and odial is reloaded with a change to the menu of another application only
- **THEN** the turn goes on

#### Scenario: Changed settings
- **WHEN** `hide_after`, `menu_slices` or another setting is changed and odial is reloaded
- **THEN** the dial uses the new value

#### Scenario: New key
- **WHEN** the new configuration uses a key that the old one did not, and odial is reloaded
- **THEN** the dial can send that key

#### Scenario: Reloaded during the start
- **WHEN** the configuration is changed and odial is reloaded while it is still starting
- **THEN** all of the new configuration is used, as with a later reload

#### Scenario: File removed
- **WHEN** the user's configuration file has been removed and odial is reloaded
- **THEN** the defaults are used

### Requirement: Unusable configuration when reloading
If the configuration cannot be used when reloading, the system SHALL keep using the old one completely and SHALL log the file and the problem.

#### Scenario: Mistake in the file
- **WHEN** the file has a setting with an impossible value and odial is reloaded
- **THEN** the dial works as before, and the log names the file and the setting

#### Scenario: Layout missing
- **WHEN** the touchpad is unknown and the new configuration has no layout
- **THEN** the dial works as before, and the log names the touchpad's id and the `[layout]` setting

### Requirement: Reloading keeps the limits
Reloading SHALL NOT give the system any access that it gave up at the start, SHALL NOT let a configured layout replace the built-in one of a known touchpad in an installed odial, and SHALL NOT create an input device while another user is at the screen.

#### Scenario: Another user at the screen
- **WHEN** odial is reloaded with a new key while another user is at the screen
- **THEN** no input device appears until the first user is back, and the key works then

#### Scenario: Large layout
- **WHEN** an installed odial knows the touchpad and is reloaded with a layout as large as the touchpad
- **THEN** the dial keeps its real size

### Requirement: Preview from the settings window
The system SHALL accept menus from the settings window that are not in the configuration file, and SHALL use them, including their keys, until the window has saved them, closes or crashes. It SHALL then use the file again. Everything but the menus SHALL stay as in the file.

#### Scenario: Trying a change
- **WHEN** the user has changed a function to another key without saving, and turns the dial
- **THEN** the new key is sent

#### Scenario: Window crashes
- **WHEN** the settings window ends without closing the preview
- **THEN** the dial has the menus of the file again

#### Scenario: Preview that cannot be used
- **WHEN** a preview has a mistake
- **THEN** it is refused, and the dial keeps what it had

#### Scenario: Another user at the screen
- **WHEN** a preview arrives while another user is at the screen
- **THEN** no device is created or used

### Requirement: Opening the settings from the touchpad
Holding the centre SHALL do the same as a click on the dial on the screen, also without a display or with the picture switched off. The settings SHALL run without the access that odial has to the devices, and SHALL outlive odial.

#### Scenario: Game in full screen
- **WHEN** a game without a menu of its own fills the screen, and the user holds the centre
- **THEN** the settings window is in front of the game and active, and asks whether to add it

#### Scenario: Already open
- **WHEN** a settings window is open behind the game and the user holds the centre
- **THEN** that window comes to the front, and no other one opens

#### Scenario: Not installed
- **WHEN** the settings program is missing
- **THEN** the dial goes on working and the log says what is missing

#### Scenario: Someone else at the screen
- **WHEN** another user is at the screen and holds the centre
- **THEN** no settings of the first user open

### Requirement: Reporting skipped settings
When the system starts, is reloaded or checks the configuration, it SHALL name everything in the file that it skips, with the line.

#### Scenario: File of a later version
- **WHEN** odial is reloaded with a file that has a new key for a function and a setting of a later version
- **THEN** the new key is sent, and the log names the unknown setting and its line

#### Scenario: Checking
- **WHEN** the user checks a file with a misspelled setting with `--check`
- **THEN** the program names the setting and its line, and ends with status 0
