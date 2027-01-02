# configuration Specification

## Purpose

Lets users describe what the dial does, per application, in one readable file, and supplies working defaults when they have not written one.

## Requirements

### Requirement: Built-in defaults
The system SHALL work without a configuration file. Any omitted setting SHALL take its documented default, and an omitted default profile SHALL provide scroll, volume and brightness functions.

#### Scenario: Empty configuration
- **WHEN** the configuration is empty
- **THEN** the dial does not switch off because it is idle, the rotation threshold is 90 degrees and the menu has at least 4 slices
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
The system SHALL use the first application entry that matches the active window, and the default profile when none matches. Matching SHALL ignore case and look for the configured text inside the window class or executable path, or inside the window title for title patterns. A pattern for a whole name is the exception. Text for the class or executable that ends with a digit SHALL only match where no other digit follows.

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

### Requirement: Display position
The configuration SHALL accept a `[display]` section with the position of the on-screen dial: `center`, an edge, or a corner, and its distance, at most 1000 points, from the edges of the area that panels leave free. Without it the dial SHALL be in the centre.

#### Scenario: Corner
- **WHEN** the position is `bottom-right` and the margin 40
- **THEN** the dial appears 40 points from the right edge, and 40 points above the panel at the bottom, or above the edge if there is none

#### Scenario: Unknown position
- **WHEN** the position is none of the known ones
- **THEN** the dial is in the centre, and the setting and its line are reported

### Requirement: Values of the built-in functions
The built-in Volume and Brightness functions SHALL show their current value in percent, using only what a KDE Plasma system, or Windows with odial, already has.

#### Scenario: Volume
- **WHEN** the built-in Volume function is open and the default output is at 45 %
- **THEN** its value is 45 with the unit %

#### Scenario: Brightness
- **WHEN** the built-in Brightness function is open and the backlight is at 300000 of 400000
- **THEN** its value is 75 with the unit %

#### Scenario: On Windows
- **WHEN** one of them is open on Windows
- **THEN** its value is the number that Windows itself shows for the volume or the brightness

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
The section `[display]` SHALL accept the setting `style`, which is one of `classic`, `dusk`, `kde`, `windows`, `light` and `minimal`. It SHALL be `classic` by default on Linux and `windows` on Windows.

#### Scenario: Left out
- **WHEN** the configuration does not mention `style` on Linux
- **THEN** the dial looks as it did before there were styles

#### Scenario: Unknown style
- **WHEN** the style is none of these
- **THEN** the style is the default one, and the setting and its line are reported

#### Scenario: Left out on Windows
- **WHEN** the configuration does not mention `style` on Windows
- **THEN** the dial has the colours of Windows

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

### Requirement: Name of an application
An `[[app]]` entry SHALL be able to have a `name` for people. It SHALL NOT change which windows the entry is for. An empty name SHALL be refused.

#### Scenario: Named game
- **WHEN** an entry matches "steam_app_123" and has the name "Blue Estate"
- **THEN** it is used for windows of the class `steam_app_123`, and not for others with "Blue Estate" in their title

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
The system SHALL accept every file that a released version accepts, and report nothing in it but `swipe = false`. Its settings SHALL keep their meaning, except for those in "Settings without effect", and except that text for a class or executable that ends with a digit no longer matches a longer number, see "Application profiles".

#### Scenario: After an update
- **WHEN** the user updates odial and has a file with every setting of an earlier release
- **THEN** the file is used, and nothing in it is reported but `swipe = false`

### Requirement: Icons on Windows
On Windows, an icon that is only a file name SHALL be looked for among the icons that come with odial, and nowhere else. An icon on another computer or a network drive SHALL NOT be opened. The built-in functions, the ready-made ones and the ready-made menus SHALL use these.

#### Scenario: Built-in function
- **WHEN** the dial opens without a configuration file
- **THEN** Scroll, Volume and Brightness have an icon each

#### Scenario: Configuration from Linux
- **WHEN** an icon is a path that does not exist on Windows
- **THEN** the dial shows the title of that function instead

#### Scenario: Unknown name
- **WHEN** an icon is a file name that odial has no icon for
- **THEN** the dial shows the title of that function instead, also if a file with that name is in the current folder

#### Scenario: Icon on another computer
- **WHEN** an icon is a path to a computer in the network, and that does not answer
- **THEN** the dial shows the title of that function instead, without waiting for it

### Requirement: Same file on both systems
A configuration that one system accepts SHALL be accepted by the other. The styles `kde` and `windows` SHALL both mean the colours of the desktop that odial runs on.

#### Scenario: File from Linux
- **WHEN** a file with `style = "kde"` is used on Windows
- **THEN** the dial has the colours of Windows

#### Scenario: File from Windows
- **WHEN** a file with `style = "windows"` is used on Linux
- **THEN** the dial has the colours of the KDE colour scheme

### Requirement: Whole names
A pattern for the class or executable that starts with `=` SHALL only match if the rest of it is the whole window class, the file name of the executable with or without `.exe`, or the application id that Windows has for the window. The folders of the executable SHALL NOT count. An `=` without a name SHALL be rejected.

#### Scenario: Whole name
- **WHEN** an entry matches "=Code" and the active executable is `C:\Programs\code.exe`
- **THEN** that entry's functions are used

#### Scenario: Whole name in another one
- **WHEN** an entry matches "=Code" and the active executable is `C:\Code\Adobe Media Encoder.exe`
- **THEN** the entry is not used

### Requirement: Settings without effect
The configuration SHALL accept the settings `activation_time` and `swipe` of earlier versions with any value. They SHALL have no effect. `swipe = false` SHALL be reported with its line, because the user had switched the swipe off. The others SHALL NOT be reported, because every copy of the earlier defaults has them.

#### Scenario: File of an earlier version
- **WHEN** a file has `activation_time = 1.0` and `swipe = false`
- **THEN** it is accepted, the swipe switches the dial, and the second setting and its line are reported

#### Scenario: Copy of the earlier defaults
- **WHEN** a file has `activation_time = 1.0` and `swipe = true`
- **THEN** it is accepted, and nothing is reported

### Requirement: Key of a function
A function that can be turned SHALL accept `modifier` with "shift", "ctrl" or "alt", also in a group. The system SHALL reject it for a group itself and for a function without a rotation action, and SHALL reject the same key twice in one menu with its groups. No built-in function SHALL have a key.

#### Scenario: Volume with Shift
- **WHEN** the function Volume has `modifier = "shift"`
- **THEN** it is in the menu as before, and also used while Shift is held

#### Scenario: Same key twice
- **WHEN** two functions of one menu have `modifier = "ctrl"`
- **THEN** the configuration is rejected, and the message names the key and both functions

#### Scenario: Same key in two menus
- **WHEN** a function for one application and one for all others have the same key
- **THEN** both are accepted

#### Scenario: Key of a later version
- **WHEN** a function has `modifier = "hyper"`
- **THEN** the function works from the menu, and the line is named as skipped

### Requirement: Setting for a wheel
A function SHALL accept `wheel` instead of actions. It SHALL have `hold`, a keyboard key, a mouse button or a button, trigger or direction of an Xbox controller. It MAY have `aim`: "cursor", "mouse", "right-stick" or "left-stick", by default "right-stick" for the controller and "cursor" for others. For the cursor and the mouse, it MAY have `reach`, from 10 to 2000, by default 150. For the mouse, it MAY have `back`, by default false.

#### Scenario: Only the button
- **WHEN** a function has `wheel = { hold = "KEY_TAB" }`
- **THEN** it points with the cursor at a distance of 150

#### Scenario: Middle mouse button
- **WHEN** a function has `wheel = { hold = "BTN_MIDDLE", aim = "mouse", reach = 300 }`
- **THEN** it holds the middle mouse button and moves the mouse by 300

#### Scenario: Back to where it was
- **WHEN** a function has `wheel = { hold = "KEY_Z", aim = "mouse", back = true }`
- **THEN** it moves the mouse, and brings the cursor back after the button

#### Scenario: Left bumper
- **WHEN** a function has `wheel = { hold = "BTN_TL" }`
- **THEN** it holds the left bumper and points with the right stick

#### Scenario: Unknown way to point
- **WHEN** a file of a later version has `aim = "gyro"`
- **THEN** the function is left out and named with its line, because it would otherwise point in a way that the game does not expect

### Requirement: What does not fit a wheel
The system SHALL reject `wheel` for a group and beside an action, `threshold`, `value`, `unit` or `modifier`, `reach` with a stick, and `back` with anything but the mouse. Actions SHALL NOT accept buttons of a controller.

#### Scenario: Gamepad button as a key
- **WHEN** an action has `keys = ["BTN_TL"]`
- **THEN** the configuration is refused as before, because only a wheel uses the gamepad

#### Scenario: Wheel and turning
- **WHEN** a function has `wheel` and `clockwise`
- **THEN** the configuration is refused, and the message names the function

### Requirement: Functions without the dial on the screen
A function SHALL accept `show`, by default true. A group SHALL NOT.

#### Scenario: Only one function
- **WHEN** an app has two functions, and one of them has `show = false`
- **THEN** the configuration is accepted, and only that function keeps the dial off the screen

#### Scenario: Group
- **WHEN** a group has `show = false`
- **THEN** the configuration is refused, and the message says what a group can have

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
