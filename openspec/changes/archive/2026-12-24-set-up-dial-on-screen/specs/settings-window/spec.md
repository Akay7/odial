## ADDED Requirements

### Requirement: Dial on the screen
The window SHALL have a page on which the user switches the dial on the screen on or off, and chooses after how many whole seconds without a touch it leaves the screen, or that it stays. The page SHALL have a tab of its own beside the one for the apps, and the list of apps SHALL only be shown with the menus of the apps. The page SHALL show what the file says, or else the defaults.

#### Scenario: Apart from the apps
- **WHEN** the user opens the page for the dial on the screen
- **THEN** the list of apps is not there, and "Apps" leads back to the menu that was open before

#### Scenario: Other time
- **WHEN** the user enters 10 seconds
- **THEN** the file has `hide_after = 10`, the rest of it is unchanged, and an unused dial leaves the screen after 10 seconds

#### Scenario: Stay
- **WHEN** the user switches the time off
- **THEN** the file has `hide_after = 0`, and the dial stays until it is closed or switched off

#### Scenario: Time switched on again
- **WHEN** the time was off and the user switches it on
- **THEN** 5 seconds are suggested

#### Scenario: No number
- **WHEN** the user has left the field empty or entered something that is not a whole number above 0
- **THEN** the file keeps the last valid time, and the window says what to enter

#### Scenario: Picture off
- **WHEN** the user switches the dial on the screen off
- **THEN** the time cannot be changed, but keeps its value

### Requirement: Saving the dial on the screen at once
Every change on this page SHALL be saved and used at once, without a button, and SHALL follow the same rules for the file as saving a menu. Changes to menus that are not saved yet SHALL NOT be saved with it, and SHALL stay in the window.

#### Scenario: Menus that are not saved
- **WHEN** the user has changed a menu without saving it, and then switches the dial on the screen off
- **THEN** the file has `show = false` and the old menu, and the new menu can still be saved

#### Scenario: Not possible
- **WHEN** the file cannot be written, or another program has changed it in the meantime
- **THEN** the window says why, and the page shows what applied before

## MODIFIED Requirements

### Requirement: Saving
No change to a menu SHALL be written before the user saves. Saving SHALL change only what the user changed: other sections and settings that the window does not show SHALL stay, and so SHALL comments, except those of something that the user deletes and those inside a list that is written in one piece, such as `app = [{ ... }]`. The window SHALL NOT write a configuration that odial refuses, and SHALL show the reason instead.

#### Scenario: First use
- **WHEN** there is no file and the user adds a menu for one application and saves
- **THEN** the new file contains that application, and the built-in normal menu still applies

#### Scenario: Hidden settings
- **WHEN** the user changes the title of a function that has a `threshold` and a `value`
- **THEN** both are still there after saving

#### Scenario: Application without functions
- **WHEN** an application has no functions and the user saves
- **THEN** nothing is written, and the window names the application

#### Scenario: File with a mistake
- **WHEN** the existing file cannot be read by odial
- **THEN** the window shows the mistake and does not overwrite the file

#### Scenario: File changed meanwhile
- **WHEN** another program has changed the file since the window was opened
- **THEN** saving does not overwrite it, and the window says why

#### Scenario: Closing
- **WHEN** the user closes the window with changes that are not saved, or while something has been entered in a function
- **THEN** the window asks first

#### Scenario: Use at once
- **WHEN** saving succeeds and odial runs as a service
- **THEN** odial uses the new menus without the user doing anything else; if it does not run as a service, the window says so
