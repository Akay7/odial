# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Minimal style
The style `minimal` SHALL show a thin ring with the icons and the title, and no filled background except a half-transparent dark label behind the texts in the centre. Text and icons SHALL have an outline or shadow, so that they can be read on light and on dark windows.

#### Scenario: On a white window
- **WHEN** a white window is behind the dial
- **THEN** the title and the icons can be seen, and between them the window

#### Scenario: Nothing selected
- **WHEN** nothing is selected and no function has a key
- **THEN** there is no label either
