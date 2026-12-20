## ADDED Requirements

### Requirement: Groups
The window SHALL let the user add a group with a name to a menu, open it, rename it, move it and delete it with its functions. An open group SHALL offer the same for its functions as a menu, except for adding groups, and a way back to the menu. A new group SHALL have an icon.

#### Scenario: New group
- **WHEN** the user adds the group "Programs" and adds a function in it
- **THEN** after saving, the dial's menu has the entry Programs with that function in it

#### Scenario: Empty group
- **WHEN** a group has no functions and the user saves
- **THEN** nothing is written, and the window names the group and its application

#### Scenario: Groups in the file
- **WHEN** the user moves or renames a group that was written by hand
- **THEN** its functions, with their comments and hidden settings, stay in it

#### Scenario: Name being entered
- **WHEN** the user has typed a name for a group and closes the window or chooses another application
- **THEN** it is not lost without asking, as with a function
