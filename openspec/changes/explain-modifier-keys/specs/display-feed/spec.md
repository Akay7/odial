# Spec Delta

## ADDED Requirements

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
