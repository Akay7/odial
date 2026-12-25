# configuration Specification

## Purpose

Lets users describe what the dial does, per application, in one readable file, and supplies working defaults when they have not written one.

## Requirements

### Requirement: Built-in defaults
The system SHALL work without a configuration file. Any omitted setting SHALL take its documented default, and an omitted default profile SHALL provide scroll, volume and brightness functions.

#### Scenario: Empty configuration
- **WHEN** the configuration is empty
- **THEN** the activation time is 1 second, the idle timeout is 120 seconds, the rotation threshold is 90 degrees and the menu has at least 4 slices
- **AND** the default profile offers Scroll, Volume and Brightness

### Requirement: Actions
An action SHALL be exactly one of: a key combination, a scroll of 1 to 100 steps up or down, or a shell command. Keys SHALL be given by Linux input name and SHALL be keyboard keys or mouse buttons.

#### Scenario: Key combination
- **WHEN** an action is `{ keys = ["KEY_LEFTCTRL", "KEY_Z"] }`
- **THEN** it is read as that combination in that order

#### Scenario: Unknown key
- **WHEN** an action names a key that does not exist
- **THEN** the configuration is rejected and the message contains the key name

#### Scenario: Not a key
- **WHEN** an action names an input code that is neither a key nor a mouse button, such as `BTN_TOUCH`
- **THEN** the configuration is rejected and the message contains that name

#### Scenario: Ambiguous action
- **WHEN** an action has both keys and a command
- **THEN** the configuration is rejected

### Requirement: Application profiles
The system SHALL use the first application entry that matches the active window, and the default profile when none matches. Matching SHALL ignore case and look for the configured text inside the window class or executable path, or inside the window title for title patterns. Text for the class or executable that ends with a digit SHALL only match where no other digit follows.

#### Scenario: Match by executable
- **WHEN** an entry matches "code" and the active executable is `/usr/share/code/code`
- **THEN** that entry's functions are used

#### Scenario: Title does not match a class pattern
- **WHEN** an entry matches "firefox" and only the window title contains "firefox"
- **THEN** the entry is not used

#### Scenario: No match
- **WHEN** no entry matches the active window
- **THEN** the default profile is used

#### Scenario: Longer number
- **WHEN** an entry matches "steam_app_123" and the class of the active window is `steam_app_1234`
- **THEN** the entry is not used

#### Scenario: Newer version
- **WHEN** an entry matches "blender-5" and the class of the active window is `blender-5.1`
- **THEN** that entry's functions are used

### Requirement: Touchpad layout
The system SHALL provide a layout for known touchpads by vendor and product id. A configured layout SHALL replace it, unless the caller asks for the known layout first.

#### Scenario: Known touchpad
- **WHEN** the touchpad is 2808:0357 and no layout is configured
- **THEN** the ProArt layout is used

#### Scenario: Configured layout
- **WHEN** the configuration contains a layout
- **THEN** it is used for any touchpad

#### Scenario: Known layout first
- **WHEN** the configuration contains a layout and the caller asks for the known layout first
- **THEN** the configured layout is used only for an unknown touchpad

#### Scenario: Unknown touchpad
- **WHEN** the touchpad is unknown and no layout is configured
- **THEN** no layout is returned, so the caller can explain what to configure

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

### Requirement: Display position
The configuration SHALL accept a `[display]` section with the position of the on-screen dial: `center`, an edge, or a corner, and its distance, at most 1000 points, from the edges of the area that panels leave free. Without it the dial SHALL be in the centre.

#### Scenario: Corner
- **WHEN** the position is `bottom-right` and the margin 40
- **THEN** the dial appears 40 points from the right edge, and 40 points above the panel at the bottom, or above the edge if there is none

#### Scenario: Unknown position
- **WHEN** the position is none of the known ones
- **THEN** the configuration is rejected with a message that names the setting

### Requirement: Swipe setting
The configuration SHALL accept the setting `swipe`, which switches the corner swipe on or off. It SHALL be on by default.

#### Scenario: Switched off
- **WHEN** `swipe` is false
- **THEN** only holding the icon switches the dial

### Requirement: Values of the built-in functions
The built-in Volume and Brightness functions SHALL show their current value in percent, using only what a KDE Plasma system already has.

#### Scenario: Volume
- **WHEN** the built-in Volume function is open and the default output is at 45 %
- **THEN** its value is 45 with the unit %

#### Scenario: Brightness
- **WHEN** the built-in Brightness function is open and the backlight is at 300000 of 400000
- **THEN** its value is 75 with the unit %

#### Scenario: No backlight
- **WHEN** the computer has no backlight, or its brightness or maximum cannot be read
- **THEN** the function works without a value

### Requirement: Hiding time
The configuration SHALL accept the setting `hide_after`, the number of seconds without a touch of the dial before it disappears from the screen. It SHALL be 5 by default, and 0 SHALL mean never.

#### Scenario: Left out
- **WHEN** the configuration does not mention `hide_after`
- **THEN** the dial hides after 5 seconds

#### Scenario: Never
- **WHEN** `hide_after` is 0
- **THEN** the dial stays on the screen until it is closed or switched off

### Requirement: Function groups
A function SHALL be a group if it has a list `function` of its own. Its functions SHALL accept the same settings as those of a menu with several functions. A title MAY be used again in another group or in the main menu.

#### Scenario: Programs
- **WHEN** the default profile has a function `Programs` with the functions `Konsole` and `Firefox`
- **THEN** the menu has one entry for them, which is a group with two functions

### Requirement: Showing the dial
The section `[display]` SHALL accept the setting `show`, which switches the dial on the screen on or off. It SHALL be on by default.

#### Scenario: Left out
- **WHEN** the configuration does not mention `show`
- **THEN** the dial appears on the screen

### Requirement: Style setting
The section `[display]` SHALL accept the setting `style`, which is one of `classic`, `dusk`, `kde`, `light` and `minimal`. It SHALL be `classic` by default.

#### Scenario: Left out
- **WHEN** the configuration does not mention `style`
- **THEN** the dial looks as it did before there were styles

#### Scenario: Unknown style
- **WHEN** the style is none of these
- **THEN** the configuration is rejected with a message that names the setting

### Requirement: Size setting
The section `[display]` SHALL accept the setting `size`, which is `normal` or `compact`. It SHALL be `normal` by default, and SHALL apply to every style.

#### Scenario: Unknown size
- **WHEN** the size is neither of them
- **THEN** the configuration is rejected with a message that names the setting

### Requirement: Showing the dial for an application
An `[[app]]` entry SHALL be able to have `show`, which is `true` unless it is set. With `false`, the picture of the dial SHALL NOT appear for this application. The dial on the touchpad, its light and the functions SHALL work as without it.

#### Scenario: Without the setting
- **WHEN** an `[[app]]` entry has no `show`
- **THEN** the dial appears for this application

#### Scenario: Not for the normal menu
- **WHEN** the `[default]` section has `show`
- **THEN** the configuration is refused, because `show` in `[display]` is for all applications

### Requirement: Name of an application
An `[[app]]` entry SHALL be able to have a `name` for people. It SHALL NOT change which windows the entry is for. An empty name SHALL be refused.

#### Scenario: Named game
- **WHEN** an entry matches "steam_app_123" and has the name "Blue Estate"
- **THEN** it is used for windows of the class `steam_app_123`, and not for others with "Blue Estate" in their title
