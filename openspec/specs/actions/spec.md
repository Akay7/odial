# actions Specification

## Purpose

Defines the effect on the desktop of each action a user can configure.

## Requirements

### Requirement: Key combinations
The system SHALL press the keys in the configured order and then release them in reverse order.

#### Scenario: Undo
- **WHEN** the action is Ctrl and Z
- **THEN** Ctrl goes down, Z goes down, Z goes up and Ctrl goes up

### Requirement: Scrolling
The system SHALL scroll by whole wheel steps and SHALL also send the matching high-resolution value.

#### Scenario: Two steps down
- **WHEN** the action scrolls by -2
- **THEN** the wheel moves by -2 and its high-resolution value by -240

### Requirement: Commands
The system SHALL run commands with the shell and SHALL NOT wait for them. A command that cannot start or fails SHALL be logged.

#### Scenario: Slow command
- **WHEN** a command takes long
- **THEN** the dial keeps working meanwhile

### Requirement: Virtual device
On Linux, the system SHALL send keys and scrolling through a virtual pointing device that offers every key used anywhere in the configuration.

#### Scenario: Key of one application
- **WHEN** only one application's profile uses a key
- **THEN** the virtual device can send it

### Requirement: Keys on Windows
On Windows, the system SHALL press the same keys and mouse buttons for the same configuration as on Linux, keys by their place on a US keyboard. It SHALL NOT install a driver or create a device for that.

#### Scenario: Letters on a German keyboard
- **WHEN** the keyboard layout is German and a function sends `KEY_LEFTBRACE`
- **THEN** the program gets the key to the right of P, as from the real keyboard

#### Scenario: Arrow keys
- **WHEN** a function sends `KEY_LEFTSHIFT` and `KEY_RIGHT` while Num Lock is on
- **THEN** the program gets Shift with the arrow key, and not a digit

#### Scenario: Volume
- **WHEN** a function sends `KEY_VOLUMEUP`
- **THEN** the volume rises, and Windows shows its own display for it

#### Scenario: Mouse button
- **WHEN** a function sends `KEY_LEFTCTRL` and `BTN_MIDDLE`
- **THEN** the window under the pointer gets a middle click while Ctrl is down

#### Scenario: Scrolling
- **WHEN** a function scrolls two steps down
- **THEN** the window under the pointer scrolls by two wheel steps

### Requirement: Brightness on Windows
Windows has no keys for the brightness that a program could press. For `KEY_BRIGHTNESSUP` and `KEY_BRIGHTNESSDOWN` the system SHALL therefore change the brightness of the built-in screen itself, by 2 percentage points and within 0 to 100. It SHALL NOT press the other keys of such a shortcut.

#### Scenario: Brighter
- **WHEN** the brightness is 50 % and a function sends `KEY_BRIGHTNESSUP`
- **THEN** it is 52 %

#### Scenario: With another key
- **WHEN** a function sends `KEY_LEFTMETA` and `KEY_BRIGHTNESSUP`
- **THEN** the screen gets brighter, and the Start menu stays closed

#### Scenario: Fast rotation
- **WHEN** the finger turns by many steps in a second
- **THEN** the dial keeps working meanwhile, and the brightness ends at the value for all steps

#### Scenario: No built-in screen
- **WHEN** only an external screen is in use
- **THEN** nothing happens, the dial keeps working, and the log says why

### Requirement: Keys without a match
A key of the configuration that Windows does not have SHALL be accepted and SHALL do nothing when it is pressed. The log SHALL name it. No other key of the same shortcut SHALL be pressed then.

#### Scenario: Configuration from Linux
- **WHEN** a configuration contains a key that only Linux has
- **THEN** odial starts, all other functions work, and the log names that key

### Requirement: Shell on Windows
On Windows, commands SHALL run with the command prompt, `cmd`, as if they were typed there, without showing a window for it. They SHALL find the programs of odial by their name.

#### Scenario: Starting a program
- **WHEN** a function runs the command `start calc`
- **THEN** the calculator opens, and no black window appears

#### Scenario: Quotes
- **WHEN** a command calls a program whose path has a space, with "two words" in quotes
- **THEN** that program starts and gets "two words" as one argument

#### Scenario: Program of odial
- **WHEN** a command calls `odial --version` and the folder of odial is not in the user's `PATH`
- **THEN** it runs the odial that runs the command, also if the user's folder has another program of that name

#### Scenario: Slow value command
- **WHEN** the finger turns while a value command starts and runs
- **THEN** the dial goes on without a pause

#### Scenario: Letters in a value
- **WHEN** a value command is `echo 20 °C`
- **THEN** its value is "20 °C"

### Requirement: Programs of the administrator
Windows keeps ordinary programs from controlling programs that run as administrator. The documentation SHALL say that the dial does not work in them, and odial SHALL NOT ask for administrator rights to avoid that.

#### Scenario: Back to an ordinary program
- **WHEN** a program that runs as administrator was active and the user returns to an ordinary one
- **THEN** the dial works again, without a pressed key or a held pointer left over

### Requirement: Shortcuts while a key is held
The held key SHALL reach the active application together with the action, as with a real wheel or key. If the shortcut has the held key itself, it SHALL arrive as one shortcut, and the key SHALL still count as held afterwards. Media keys on KDE Plasma are described on their own.

#### Scenario: Scrolling with Ctrl
- **WHEN** a function with the key Ctrl scrolls, and the user holds Ctrl and turns
- **THEN** the application gets the scrolling with Ctrl, which zooms in most of them

#### Scenario: Shortcut with the held key
- **WHEN** a function with the key Ctrl sends Ctrl and Z, and the user holds the left Ctrl key and turns three steps
- **THEN** the application gets Ctrl and Z three times, and Ctrl is still held after each

#### Scenario: Key of the other side
- **WHEN** the same function runs while the user holds the right Ctrl key
- **THEN** the application gets Ctrl and Z three times as well

### Requirement: Media keys while a key is held
On KDE Plasma, a single key for the volume, the microphone, the brightness, the keyboard light or the media player SHALL do what Plasma does for it, also while Shift, Ctrl or Alt counts as held. What Plasma does for both keys together SHALL come first. If it does nothing for either, the system SHALL press the key. A step for which Plasma has not said within half a second what it does SHALL be left out.

#### Scenario: Volume with Ctrl
- **WHEN** a function with the key Ctrl sends `KEY_VOLUMEUP`, and the user holds Ctrl and turns three steps
- **THEN** the volume rises three times by the usual step, and Plasma shows it

#### Scenario: Volume with Shift
- **WHEN** Plasma has its usual shortcuts, and the same function has the key Shift instead
- **THEN** each step changes the volume by 1 %

#### Scenario: Own shortcut
- **WHEN** the user has given Ctrl and Volume Up an action of its own in the system settings
- **THEN** holding Ctrl and turning carries out that action

#### Scenario: Not a shortcut of Plasma
- **WHEN** Plasma has no action for a media key, with or without the held key
- **THEN** the key is pressed, and the active application gets it with the held key

#### Scenario: Plasma does not answer
- **WHEN** Plasma hangs while the user turns
- **THEN** the dial goes on without a pause, and none of these steps is carried out or pressed later, also if another user has come to the screen

#### Scenario: Program that does not run
- **WHEN** a program that is closed still has a shortcut for Ctrl and Volume Up
- **THEN** the volume changes as without it
