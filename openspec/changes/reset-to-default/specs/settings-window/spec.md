# Spec Delta

## ADDED Requirements

### Requirement: Resetting a menu
The menu for all other applications, and that of an application with a layout, SHALL have a button that brings back the functions which they have at first. It SHALL only work if the functions differ from those. Whether the dial is shown for the application, its name and what it is recognised by SHALL stay. The menu of any other application, one that is only for some windows of a program, and a group SHALL NOT have the button.

#### Scenario: All other apps
- **WHEN** the user has given Volume the key Ctrl and added "Undo and redo", and resets the menu for all other apps
- **THEN** it has the built-in functions again, without a key, and "Undo and redo" is gone

#### Scenario: Known app
- **WHEN** the user has deleted Zoom from the menu for Firefox, and resets it
- **THEN** it has the functions of its layout, in their order

#### Scenario: Unknown app
- **WHEN** the user opens the menu of an app without a layout
- **THEN** there is no such button

#### Scenario: Not saved yet
- **WHEN** the user resets a menu and closes the window without saving
- **THEN** the file is as it was before

### Requirement: Comments after a reset
Resetting a menu SHALL keep the comments above its first function that have an empty line below them, and all comments at the top of the file. Those of the functions that it replaces SHALL go with them.

#### Scenario: Note at the top of the file
- **WHEN** the file begins with the comment "My dial", the functions for all other apps follow, and the user resets them
- **THEN** the file still begins with this comment

#### Scenario: Comment about a function
- **WHEN** a comment is right above the first function of an app, below its other settings, and the user resets the menu of this app
- **THEN** the comment is gone

### Requirement: Resetting a function
The page of a function SHALL have a button that brings back its default, if there is a ready-made function with the title that it had when the page was opened: first one of the menu's own default, and else one of the list. It SHALL bring back everything that this version of odial knows about the function, and SHALL only work if something of that differs. Settings that it does not know SHALL stay, as with every other change of a function. The menu SHALL only change when the page is finished.

#### Scenario: Volume
- **WHEN** Volume has another shortcut, another title is entered and Ctrl is chosen, and the user resets it
- **THEN** the page shows Volume with its built-in shortcuts and without a key

#### Scenario: Function of a layout
- **WHEN** the user resets Zoom in the menu of an app whose layout has its own Zoom
- **THEN** it gets the shortcuts of that layout, and not those of the list

#### Scenario: Cancelled
- **WHEN** the user resets a function and cancels
- **THEN** the function is as it was before

#### Scenario: Own function
- **WHEN** the user opens a function with a title that no ready-made one has
- **THEN** there is no such button
