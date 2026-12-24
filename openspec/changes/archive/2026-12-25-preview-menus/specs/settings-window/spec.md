## ADDED Requirements

### Requirement: Opening on the current app
The window SHALL open on the menu that the dial has for the window that was used last. It SHALL open on the menu for all other applications if that window has no menu of its own or is not known.

#### Scenario: From Firefox
- **WHEN** Firefox has a menu of its own and the user opens the settings while working in it
- **THEN** the window shows the menu for Firefox

#### Scenario: No menu of its own
- **WHEN** the user opens the settings from an app without a menu of its own
- **THEN** the window shows the menu for all other apps

#### Scenario: odial does not run
- **WHEN** odial does not run or does not answer within half a second
- **THEN** the window opens on the menu for all other apps

### Requirement: Preview on the dial
The window SHALL give odial the chosen menu and all changes to menus at once, before they are saved. Groups and applications without functions SHALL be left out of that, and a state that odial would still refuse SHALL NOT replace the one before. Nothing of this SHALL be written to the file before the user saves.

#### Scenario: Function moved
- **WHEN** the dial is on the screen and the user moves a function up without saving
- **THEN** the dial shows the new order, and the file has the old one

#### Scenario: New group
- **WHEN** the user adds a group that has no functions yet
- **THEN** the dial keeps the menu without it, and shows the group after its first function is added

#### Scenario: odial restarted
- **WHEN** odial restarts while the window has changes that are not saved
- **THEN** the dial has them again without another change

#### Scenario: Closing without saving
- **WHEN** the user closes the window without saving
- **THEN** the dial has the menus of the file again
