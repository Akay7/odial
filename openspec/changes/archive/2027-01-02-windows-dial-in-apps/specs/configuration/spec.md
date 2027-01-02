# configuration Specification Delta

## ADDED Requirements

### Requirement: Dial of Windows for an application
An `[[app]]` entry SHALL accept `windows_dial`, true or false, by default false. With true, the entry SHALL NOT need functions. Where Windows has no such dial, an entry without functions SHALL then have those for all other applications. The setting SHALL be accepted on every system, so that one file fits all.

#### Scenario: One app
- **WHEN** one of two apps has `windows_dial = true`
- **THEN** the configuration is accepted, and only that app leaves the dial to Windows

#### Scenario: Without functions
- **WHEN** an entry has `windows_dial = true` and no functions, and odial runs on Linux
- **THEN** the configuration is accepted, and the dial has the functions for all other applications in that app

#### Scenario: For all others
- **WHEN** `[default]` has `windows_dial`
- **THEN** it is skipped like every unknown setting, and the log names its line

## MODIFIED Requirements

### Requirement: Validation
The system SHALL reject a configuration that cannot work: thresholds outside 1 to 360 degrees, non-positive geometry, negative times, a centre button as large as its dial, menus with more than 36 functions or, unless `windows_dial` is true, without any, functions without any action, groups with anything but a title, an icon and functions, groups in groups, repeated titles in one menu, empty patterns, app entries without a pattern, and menu functions that have both rotation and press actions.

#### Scenario: Misspelled setting
- **WHEN** a setting name is misspelled
- **THEN** the rest of the configuration is used, and the misspelled name and its line are reported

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
