## MODIFIED Requirements

### Requirement: Validation
The system SHALL reject a configuration that cannot work: thresholds outside 1 to 360 degrees, non-positive geometry, negative times, a centre button as large as its dial, profiles and groups without functions or with more than 36, functions without any action, groups with anything but a title, an icon and functions, groups in groups, repeated titles in one menu, empty patterns, app entries without a pattern, and menu functions that have both rotation and press actions.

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

### Requirement: Display position
The configuration SHALL accept a `[display]` section with the position of the on-screen dial: `center`, an edge, or a corner, and its distance, at most 1000 points, from the edges of the area that panels leave free. Without it the dial SHALL be in the centre.

#### Scenario: Corner
- **WHEN** the position is `bottom-right` and the margin 40
- **THEN** the dial appears 40 points from the right edge, and 40 points above the panel at the bottom, or above the edge if there is none

#### Scenario: Unknown position
- **WHEN** the position is none of the known ones
- **THEN** the dial is in the centre, and the setting and its line are reported

### Requirement: Style setting
The section `[display]` SHALL accept the setting `style`, which is one of `classic`, `dusk`, `kde`, `light` and `minimal`. It SHALL be `classic` by default.

#### Scenario: Left out
- **WHEN** the configuration does not mention `style`
- **THEN** the dial looks as it did before there were styles

#### Scenario: Unknown style
- **WHEN** the style is none of these
- **THEN** the style is `classic`, and the setting and its line are reported

### Requirement: Size setting
The section `[display]` SHALL accept the setting `size`, which is `normal` or `compact`. It SHALL be `normal` by default, and SHALL apply to every style.

#### Scenario: Unknown size
- **WHEN** the size is neither of them
- **THEN** the size is `normal`, and the setting and its line are reported

### Requirement: Showing the dial for an application
An `[[app]]` entry SHALL be able to have `show`, which is `true` unless it is set. With `false`, the picture of the dial SHALL NOT appear for this application. The dial on the touchpad, its light and the functions SHALL work as without it.

#### Scenario: Without the setting
- **WHEN** an `[[app]]` entry has no `show`
- **THEN** the dial appears for this application

#### Scenario: Not for the normal menu
- **WHEN** the `[default]` section has `show`
- **THEN** it has no effect and is reported, because `show` in `[display]` is for all applications

## ADDED Requirements

### Requirement: Files of later versions
The system SHALL skip settings and sections that it does not know, and report each with its line. A function, an application or a layout that cannot work without what was skipped SHALL be left out and reported, without looking for mistakes in it. If that leaves the default profile without functions, the built-in one SHALL be used. A mistake in what the system uses SHALL still be rejected.

#### Scenario: New settings
- **WHEN** the file has settings of a later version in every section, and sections of a later version
- **THEN** the known settings and all functions work as without them

#### Scenario: New kind of action
- **WHEN** one function of a menu has only an action of an unknown kind
- **THEN** the menu has its other functions

#### Scenario: New way to recognise an application
- **WHEN** an `[[app]]` entry has neither `match` nor `title`, but an unknown setting
- **THEN** the entry is not used for any window, and the other entries work

#### Scenario: Something required is missing
- **WHEN** a function has no title, but an unknown setting
- **THEN** the function is left out, and the other functions work

#### Scenario: Mistake beside it
- **WHEN** the file has an unknown setting and a negative time
- **THEN** the configuration is rejected, and the message names the time

### Requirement: Files of earlier versions
The system SHALL accept every file that a released version accepts, and report nothing in it. Its settings SHALL keep their meaning, except that text for a class or executable that ends with a digit no longer matches a longer number, see "Application profiles".

#### Scenario: After an update
- **WHEN** the user updates odial and has a file with every setting of an earlier release
- **THEN** the file is used, and nothing in it is reported
