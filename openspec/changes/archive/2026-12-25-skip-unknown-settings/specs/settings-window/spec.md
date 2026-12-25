## ADDED Requirements

### Requirement: Settings of later versions
The window SHALL open a file with settings that it does not know, show which ones odial skips, and keep them when it saves. What was skipped in the file SHALL NOT keep the user from saving something else.

#### Scenario: Going back to an earlier version
- **WHEN** the file has settings of a later version and the user opens the window
- **THEN** the menus can be changed as usual, and the window names the unknown settings with their lines

#### Scenario: Saving
- **WHEN** the user changes a function in such a file and saves
- **THEN** the file differs only in that function

#### Scenario: Application without functions
- **WHEN** the file has an application that a later version uses without functions, and the user chooses the one after it
- **THEN** the dial shows the functions of the chosen one

#### Scenario: Same title
- **WHEN** the user adds a function with the title of one that odial skips
- **THEN** nothing is written and the window says why, because a later version would refuse the file

#### Scenario: Unknown style
- **WHEN** the file has a style of a later version and the user changes only the size of the dial
- **THEN** the style in the file stays
