# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Virtual device
On Linux, the system SHALL send keys and scrolling through a virtual pointing device that offers every key used anywhere in the configuration.

#### Scenario: Key of one application
- **WHEN** only one application's profile uses a key
- **THEN** the virtual device can send it
