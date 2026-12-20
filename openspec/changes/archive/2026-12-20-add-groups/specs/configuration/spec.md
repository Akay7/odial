## MODIFIED Requirements

### Requirement: Validation
The system SHALL reject a configuration that cannot work: unknown fields, thresholds outside 1 to 360 degrees, non-positive geometry, negative times, a centre button as large as its dial, profiles and groups without functions or with more than 36, functions without any action, groups with anything but a title, an icon and functions, groups in groups, repeated titles in one menu, empty patterns, app entries without a pattern, and menu functions that have both rotation and press actions.

#### Scenario: Misspelled setting
- **WHEN** a setting name is misspelled
- **THEN** the configuration is rejected and the message contains the misspelled name

#### Scenario: Impossible threshold
- **WHEN** a rotation threshold is 0 or more than a full circle
- **THEN** the configuration is rejected

#### Scenario: Function without actions
- **WHEN** a function has no rotation and no press action
- **THEN** the configuration is rejected and the message contains its title

#### Scenario: Menu function with rotation and press
- **WHEN** a profile has several functions and one of them has both rotation and press actions
- **THEN** the configuration is rejected, because a press in a menu opens the function

#### Scenario: Mistake in a group
- **WHEN** a function in a group has no action
- **THEN** the configuration is rejected and the message contains the titles of the function and of the group

## ADDED Requirements

### Requirement: Function groups
A function SHALL be a group if it has a list `function` of its own. Its functions SHALL accept the same settings as those of a menu with several functions. A title MAY be used again in another group or in the main menu.

#### Scenario: Programs
- **WHEN** the default profile has a function `Programs` with the functions `Konsole` and `Firefox`
- **THEN** the menu has one entry for them, which is a group with two functions
