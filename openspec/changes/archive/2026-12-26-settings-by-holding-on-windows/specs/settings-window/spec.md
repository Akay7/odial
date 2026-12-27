# Spec Delta

## MODIFIED Requirements

### Requirement: Adding the current app
If the app that was used last has no menu of its own, the window SHALL ask in a dialog above its page whether to add one, when it opens and after each click on the dial that brings it to the front. Changes that are not saved SHALL count. Nothing else in the window SHALL react until the user has chosen. Enter SHALL add the app, and Escape SHALL not. The window SHALL NOT ask about the desktop, the taskbar or the Start menu, or if neither the class nor the executable is known.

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
An installed program SHALL be added as from the search, with its ready-made menu if it has one, and the question SHALL show its name. For any other app the question SHALL have a field for the name, with the title of its window in it until the user changes it, and the window SHALL save the class of the app with that name. Without a class, it SHALL save the path of the executable. On Windows it SHALL instead save the whole name of the program, marked with `=`.

#### Scenario: Installed program
- **WHEN** the question is about Firefox, which is installed, and the user adds it
- **THEN** Firefox gets the same entry and ready-made menu as from the search

#### Scenario: Website as a program
- **WHEN** Edge has installed a website as a program on Windows, and the question is about its window
- **THEN** the question names the website, and Edge itself gets no menu

#### Scenario: Windows game
- **WHEN** the question on Linux is about a window with the class `steam_app_123` and the title "Blue Estate", and the user adds it with that name
- **THEN** the file gets, after saving, an entry that matches "steam_app_123" and has the name "Blue Estate"

#### Scenario: Game on Windows
- **WHEN** the question is about a window of `C:\Games\Blue\BEGame.exe` on Windows, which is not in the Start menu, and the user adds it with the name "Blue Estate"
- **THEN** the file gets, after saving, an entry that matches "=BEGame" and has the name "Blue Estate"

#### Scenario: Cancelled
- **WHEN** the user changes the name and then chooses not to add the app
- **THEN** nothing has changed

#### Scenario: No name
- **WHEN** the field for the name is empty
- **THEN** the app cannot be added
