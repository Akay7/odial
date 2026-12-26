## MODIFIED Requirements

### Requirement: Menu after a click on the dial
When a click on the dial brings the open window to the front, the window SHALL change to the menu that it would open on now. If it already has that menu, it SHALL stay as it is, for example with an open group. Asking whether to add an app is described on its own. Changes that are not saved SHALL stay in it.

#### Scenario: Another app
- **WHEN** the window shows the menu for Firefox, and the user changes to GIMP, which has a menu of its own, and clicks on the dial
- **THEN** the window is in front and shows the menu for GIMP

#### Scenario: Without a click on the dial
- **WHEN** the user changes to GIMP and back to the window, for example with the task bar
- **THEN** the window still shows the menu for Firefox

### Requirement: Clicks on the dial that leave the menu alone
A click while the window is the active one already SHALL NOT change its menu, and neither SHALL one on a desktop where it cannot be brought to the front. While the form for a function or a group's name is open, or a wrong time is entered, the window SHALL stay where it is and say what to finish first.

#### Scenario: Window already in front
- **WHEN** the user has chosen another menu in the window, which is the active one, and clicks on the dial
- **THEN** the window keeps that menu

#### Scenario: Function being entered
- **WHEN** the user is entering a function for Firefox, changes to GIMP and clicks on the dial
- **THEN** the window still shows what was entered

#### Scenario: Name for another app
- **WHEN** the user is entering the name of a group, changes to a game without a menu and clicks on the dial
- **THEN** the form stays, the window says to finish it first, and does not ask about the game

### Requirement: Click on the dial that leads to an offer
After such a click, the search for applications and the page for the dial on the screen SHALL give way to the menu for all other applications if the window asks whether to add the app. An application that was added and has no functions yet SHALL count as one with a menu.

#### Scenario: From the search
- **WHEN** the search is open, and the user starts a game without a menu and clicks on the dial
- **THEN** the window shows the menu for all other apps, and the question above it

#### Scenario: From a group
- **WHEN** a group in the menu for all other apps is open, and the user clicks on the dial in a game without a menu and chooses not to add it
- **THEN** the group is still open

#### Scenario: No functions yet
- **WHEN** the user has added a game, goes back to it before adding a function, and clicks on the dial
- **THEN** the window shows the menu for the game, which is still empty, without a question

### Requirement: Adding the current app
If the app that was used last has no menu of its own, the window SHALL ask in a dialog above its page whether to add one, when it opens and after each click on the dial that brings it to the front. Changes that are not saved SHALL count. Nothing else in the window SHALL react until the user has chosen. Enter SHALL add the app, and Escape SHALL not. The window SHALL NOT ask if the class and the executable are not known, or for the desktop of KDE itself.

#### Scenario: Game
- **WHEN** the user plays a game that has no menu and opens the settings with a click on the dial
- **THEN** the window asks whether to add the game

#### Scenario: Another app
- **WHEN** the question is open, and the user changes to another app without a menu and clicks on the dial
- **THEN** the question is about that app

#### Scenario: Added
- **WHEN** the user adds the app
- **THEN** the window shows its menu

#### Scenario: Not now
- **WHEN** the user chooses not to add the app
- **THEN** nothing has changed, the window shows the menu for all other apps, and asks again after the next click on the dial in that app

#### Scenario: Removed again
- **WHEN** the user removes the app without saving, and clicks on the dial in it
- **THEN** the window asks again

#### Scenario: Closing
- **WHEN** the user closes the window while it asks, and there are no unsaved changes
- **THEN** the window closes, and nothing has been added

#### Scenario: Unsaved changes
- **WHEN** the user closes the window while it asks, and there are unsaved changes
- **THEN** the question about these comes first, and after saving, the window closes without asking again

#### Scenario: Desktop
- **WHEN** the user clicks on the dial while the desktop is the active window
- **THEN** the window does not ask

#### Scenario: odial does not run
- **WHEN** odial does not run or is too old to tell the app
- **THEN** the window does not ask, and works as before

### Requirement: What is added for the current app
An installed program SHALL be added as from the search, with its ready-made menu if it has one, and the question SHALL show its name. For any other app the question SHALL have a field for the name, with the title of its window in it until the user changes it, and the window SHALL save the class of the app with that name. Without a class, it SHALL save the path of the executable.

#### Scenario: Installed program
- **WHEN** the question is about Firefox, which is installed, and the user adds it
- **THEN** Firefox gets the same entry and ready-made menu as from the search

#### Scenario: Windows game
- **WHEN** the question is about a window with the class `steam_app_123` and the title "Blue Estate", and the user adds it with that name
- **THEN** the file gets, after saving, an entry that matches "steam_app_123" and has the name "Blue Estate"

#### Scenario: Cancelled
- **WHEN** the user changes the name and then chooses not to add the app
- **THEN** nothing has changed

#### Scenario: No name
- **WHEN** the field for the name is empty
- **THEN** the app cannot be added
