## ADDED Requirements

### Requirement: Showing what is not saved
The window SHALL mark every menu in the list that differs from the file, and the tab for the apps while there is one. In an open menu it SHALL mark the functions that are new or changed. The functions of a group SHALL be compared with those of the group with the same title in the file, or at the same place if the group has got another title. Marks SHALL go when the changes are saved or undone.

#### Scenario: Changed function
- **WHEN** the user changes a function in the menu for Firefox
- **THEN** Firefox and this function are marked, and "Not saved: Firefox" is beside the button

#### Scenario: Function moved or deleted
- **WHEN** the user only moves or deletes a function
- **THEN** the menu is marked, but none of its functions

#### Scenario: Same function in a group
- **WHEN** the user adds "Volume" to a group, and the menu itself has "Volume" already
- **THEN** the one in the group is marked

#### Scenario: Page for the dial
- **WHEN** a menu is not saved and the user is on the page for the dial on the screen
- **THEN** the mark at the tab for the apps can be seen there

#### Scenario: Saved
- **WHEN** the user saves
- **THEN** no marks are left

### Requirement: Naming what is not saved
Beside the button for saving, the window SHALL name the changed menus and the apps that were removed, unless there is something else to say. If there are more than three, it SHALL name three and say how many more there are.

#### Scenario: App removed
- **WHEN** the user removes Firefox
- **THEN** the window names Firefox as removed and not saved

#### Scenario: Many apps
- **WHEN** the menus of five apps are not saved
- **THEN** three of them are named, followed by "and 2 more"
