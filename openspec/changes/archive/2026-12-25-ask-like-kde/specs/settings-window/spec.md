## ADDED Requirements

### Requirement: Asking before closing
When the user closes the window with changes that are not saved, or while something has been entered in a form, the window SHALL ask in a dialog above its page whether to save the changes, discard them or cancel. Nothing else in the window SHALL react until the user has chosen. Enter SHALL save, and Escape SHALL cancel.

#### Scenario: Save
- **WHEN** the user chooses to save
- **THEN** the changes are saved, with those in an open form, odial uses them if it runs as a service, and the window closes

#### Scenario: Cannot be saved
- **WHEN** the user chooses to save, and something is missing in the form, or odial would refuse the configuration
- **THEN** the window stays open, with everything that was entered, and says why

#### Scenario: Discard
- **WHEN** the user chooses to discard the changes
- **THEN** the window closes, and the file stays as it was

#### Scenario: Cancel
- **WHEN** the user cancels
- **THEN** everything that was entered is still there, and a shortcut that was being recorded can be recorded again

### Requirement: Colour of buttons
The text of a button SHALL have the colour of the desktop for buttons, also if the button takes something away, as in the programs of KDE.

#### Scenario: Remove an app
- **WHEN** a menu of an app is open
- **THEN** "Remove app" looks like the other buttons
