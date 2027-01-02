# settings-window Specification Delta

## ADDED Requirements

### Requirement: Choosing the dial of Windows for an app
On Windows, the page of an app SHALL have a switch for using the dial of Windows there, off unless the file says otherwise. While it is on, the page SHALL say what happens then, and SHALL NOT show the functions, what changes them, or the switch for the dial on the screen. The functions SHALL stay in the file. It SHALL be tried and saved like the rest of the page. On Linux, there SHALL be no such switch, and the setting SHALL stay in the file.

#### Scenario: Switched on
- **WHEN** the user switches it on for one app and saves
- **THEN** the functions of that app are not on the page any more, and the file has them and `windows_dial = true`

#### Scenario: Switched off again
- **WHEN** the user switches it off again
- **THEN** the functions are back, and the setting is gone if the file did not have it before, and otherwise it is `false`, with its comment

#### Scenario: App without functions
- **WHEN** the user adds an app that has no ready-made menu, switches it on and saves
- **THEN** the file has the app with `windows_dial = true` and no functions

#### Scenario: Off without functions
- **WHEN** the user switches it off for such an app and saves
- **THEN** nothing is written, and the window names the application

#### Scenario: Group without functions
- **WHEN** the menu has a new group without functions, and the user switches it on and saves
- **THEN** that group is gone, because nobody could see what keeps the menu from being saved

#### Scenario: Mistake in the functions
- **WHEN** the app has two functions with the same name, which odial refuses, and the user switches it on and saves
- **THEN** nothing is written, and the window says why and that the functions are there again when this is off

#### Scenario: What the page says
- **WHEN** the user switches it on
- **THEN** the page says that turning scrolls or does what the app uses it for, that holding the centre opens the menu of Windows, and that odial keeps the dial if the touchpad driver of ASUS is missing

#### Scenario: Other apps
- **WHEN** the user opens the page for all other apps
- **THEN** it has no such switch

#### Scenario: On Linux
- **WHEN** the file has the setting, and the user changes a function of that app on Linux and saves
- **THEN** the page shows no switch, and the file still has the setting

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
- **WHEN** an application has no functions, does not use the dial of Windows, and the user saves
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
- **WHEN** saving succeeds on Linux and odial runs as a service
- **THEN** odial uses the new menus without the user doing anything else; if it does not run as a service, the window says so

### Requirement: Preview on the dial
The window SHALL give odial the chosen menu and all changes to menus at once, before they are saved. Groups without functions SHALL be left out of that, and so SHALL applications without any that do not use the dial of Windows, and a state that odial would still refuse SHALL NOT replace the one before. Nothing of this SHALL be written to the file before the user saves.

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

### Requirement: Functions
Unless the chosen application uses the dial of Windows, the window SHALL show its functions in their order, and SHALL let the user add, change, move and delete them. A function SHALL be either turned, with an action for each direction, or pressed, with one action. An action SHALL be a shortcut, a command or scrolling.

#### Scenario: Ready-made function
- **WHEN** the user adds "Zoom" from the list
- **THEN** turning right sends Ctrl and = and turning left sends Ctrl and -

#### Scenario: Own shortcut
- **WHEN** the user records a shortcut and presses Ctrl, Shift and Z
- **THEN** the action sends exactly these keys

#### Scenario: Normal menu
- **WHEN** the file has no functions for all other applications
- **THEN** the window shows the built-in ones

### Requirement: Switching the picture off for an app
The menu of an application that does not use the dial of Windows SHALL have a switch for whether the dial appears on the screen for it. It SHALL be saved like the other changes to a menu, and mark the menu as not saved until then. While the picture is switched off for all applications, the switch SHALL NOT be usable.

#### Scenario: Game
- **WHEN** the user switches the picture off in the menu of a game and saves
- **THEN** its entry in the file has `show = false`, and nothing else has changed

#### Scenario: On again
- **WHEN** the user switches it on again
- **THEN** the menu has no changes that are not saved, if there are no others

### Requirement: Resetting a menu
The menu for all other applications, and that of an application with a layout, SHALL have a button that brings back the functions which they have at first. It SHALL only work if the functions differ from those. Whether the dial is shown for the application, its name and what it is recognised by SHALL stay. The menu of any other application, one that is only for some windows of a program, and a group SHALL NOT have the button, and neither SHALL one that uses the dial of Windows.

#### Scenario: All other apps
- **WHEN** the user has given Volume the key Ctrl and added "Undo and redo", and resets the menu for all other apps
- **THEN** it has the built-in functions again, without a key, and "Undo and redo" is gone

#### Scenario: Known app
- **WHEN** the user has deleted Zoom from the menu for Firefox, and resets it
- **THEN** it has the functions of its layout, in their order

#### Scenario: Unknown app
- **WHEN** the user opens the menu of an app without a layout
- **THEN** there is no such button

#### Scenario: Not saved yet
- **WHEN** the user resets a menu and closes the window without saving
- **THEN** the file is as it was before
