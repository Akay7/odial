## MODIFIED Requirements

### Requirement: Menu after a click on the dial
When a click on the dial brings the open window to the front, the window SHALL change to the menu that it would open on now. If it already has that menu, it SHALL stay as it is, for example with an open group. Leading to an offer is described on its own. Changes that are not saved SHALL stay in it.

#### Scenario: Another app
- **WHEN** the window shows the menu for Firefox, and the user changes to GIMP, which has a menu of its own, and clicks on the dial
- **THEN** the window is in front and shows the menu for GIMP

#### Scenario: Without a click on the dial
- **WHEN** the user changes to GIMP and back to the window, for example with the task bar
- **THEN** the window still shows the menu for Firefox

### Requirement: Clicks on the dial that leave the menu alone
A click while the window is the active one already SHALL NOT change its menu, and neither SHALL one on a desktop where it cannot be brought to the front. While the form for a function, a group's name or an app's name is open, or a wrong time is entered, the window SHALL stay where it is and say what to finish first.

#### Scenario: Window already in front
- **WHEN** the user has chosen another menu in the window, which is the active one, and clicks on the dial
- **THEN** the window keeps that menu

#### Scenario: Function being entered
- **WHEN** the user is entering a function for Firefox, changes to GIMP and clicks on the dial
- **THEN** the window still shows what was entered

#### Scenario: Name for another app
- **WHEN** the window asks for the name of a game, and the user clicks on the dial while in another app without a menu
- **THEN** the question for the game stays, and the window says to finish it first

## ADDED Requirements

### Requirement: Click on the dial that leads to an offer
After such a click, the search for applications and the page for the dial on the screen SHALL give way to the menu for all other applications if that has an offer to add the app. An application that was added and has no functions yet SHALL count as one with a menu.

#### Scenario: From the search
- **WHEN** the search is open, and the user starts a game without a menu and clicks on the dial
- **THEN** the window shows the menu for all other apps, with the offer to add the game

#### Scenario: No functions yet
- **WHEN** the user has added a game, goes back to it before adding a function, and clicks on the dial
- **THEN** the window shows the menu for the game, which is still empty

### Requirement: Adding the current app
If the app that was used last has no menu of its own, the menu for all other applications SHALL offer to add it. That app SHALL be the one from when the window opened, or from the last click on the dial that brought it to the front. The offer SHALL take changes that are not saved into account. There SHALL be no offer if the class and the executable of the app are not known.

#### Scenario: Game
- **WHEN** the user plays a game that has no menu and opens the settings with a click on the dial
- **THEN** the window shows the menu for all other apps, with an offer to add the game

#### Scenario: Another app
- **WHEN** the window is open, and the user changes to another app without a menu and clicks on the dial
- **THEN** the offer is for that app

#### Scenario: Added
- **WHEN** the user has added the app
- **THEN** the window shows its menu, and the offer is gone

#### Scenario: Removed again
- **WHEN** the user removes the app without saving
- **THEN** the menu for all other apps has the offer again

#### Scenario: odial does not run
- **WHEN** odial does not run or is too old to tell the app
- **THEN** there is no offer, and the window works as before

### Requirement: What is added for the current app
An installed program SHALL be added as from the search, with its ready-made menu if it has one. For any other app the window SHALL ask for a name, with the title of its window as the suggestion, and SHALL save the class of the window with that name. Without a class, it SHALL save the path of the executable.

#### Scenario: Installed program
- **WHEN** the offer is for Firefox, which is installed, and the user accepts it
- **THEN** Firefox gets the same entry and ready-made menu as from the search, without a question

#### Scenario: Windows game
- **WHEN** the offer is for a window with the class `steam_app_123` and the title "Blue Estate", and the user accepts it and the suggested name
- **THEN** the file gets, after saving, an entry that matches "steam_app_123" and has the name "Blue Estate"

#### Scenario: Cancelled
- **WHEN** the user cancels the question for the name
- **THEN** nothing has changed, and the offer is still there

#### Scenario: No name
- **WHEN** the user empties the name and confirms
- **THEN** the window asks for a name and adds nothing

### Requirement: Names from the file
An application with a `name` in the file SHALL be shown with it.

#### Scenario: Named game
- **WHEN** the file has an entry with the name "Blue Estate"
- **THEN** the list and the heading of its menu show "Blue Estate" and not its pattern
