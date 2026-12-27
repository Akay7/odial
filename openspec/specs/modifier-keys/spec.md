# modifier-keys Specification

## Purpose

Knows whether the user holds Shift, Ctrl or Alt, so that the dial can use a function for it, and learns nothing else about the keyboard.

## Requirements

### Requirement: Held keys
On KDE Plasma 6.6 or newer and on Windows, the system SHALL know which of the keys Shift, Ctrl and Alt are held, on either side of the keyboard. It SHALL NOT read the keyboard or see other keys, and SHALL need no further rights for this. A locked key SHALL NOT count as held.

#### Scenario: Shift
- **WHEN** the user holds the right Shift key and touches the dial
- **THEN** Shift counts as held, and no longer once it is released

#### Scenario: Typing
- **WHEN** the user types a text with capital letters while the dial is on and no finger is on it
- **THEN** nothing on the screen changes, and no message goes to the display

#### Scenario: AltGr
- **WHEN** the user holds AltGr
- **THEN** no function for Ctrl or Alt is used

### Requirement: Asking only if needed
The system SHALL ask for held keys only while the configuration in use has a function with a key.

#### Scenario: No function with a key
- **WHEN** no function in the configuration has a key
- **THEN** odial does not connect to the desktop for this on Linux, and does not ask Windows

#### Scenario: Reload
- **WHEN** the configuration is reloaded with a function that has a key
- **THEN** the key works without starting odial again

### Requirement: Desktops that do not tell
If the desktop does not tell which keys are held, the dial SHALL work as if none was, and the log SHALL say so once. The system SHALL try again when the desktop has started again.

#### Scenario: Older Plasma
- **WHEN** a function has a key and odial runs on KDE Plasma 6.5
- **THEN** the function can be used from the menu, and the log says that this desktop does not tell about held keys

#### Scenario: KWin starts again
- **WHEN** KWin ends and starts again
- **THEN** the key works again without starting odial again

### Requirement: Own keys do not count
Keys that odial presses for an action SHALL NOT change which keys count as held by the user.

#### Scenario: Shortcut with another modifier
- **WHEN** the function for Shift sends Ctrl and Y, and the user holds Shift and turns fast
- **THEN** every step uses that function, and the picture does not change back in between
