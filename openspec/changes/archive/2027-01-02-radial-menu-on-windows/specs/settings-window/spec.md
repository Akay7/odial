# settings-window Specification Delta

## MODIFIED Requirements

### Requirement: Setting up a wheel
On the page for a function, the user SHALL be able to choose that it is for a radial menu, besides turning and pressing. They SHALL then choose what opens the wheel, what points in it and, for the cursor and the mouse, how far. The window SHALL NOT choose a button itself, and SHALL say what is missing until the user has.

#### Scenario: New wheel with Tab
- **WHEN** the user adds an own function called "Weapons" to a game, chooses the radial menu, records Tab and saves
- **THEN** the file has `wheel = { hold = "KEY_TAB" }` for it, and the wheel works in the game

#### Scenario: No button yet
- **WHEN** the user chooses the radial menu and ends the page without a button
- **THEN** the page stays open and says that the button is missing

#### Scenario: Back to turning
- **WHEN** the user changes a function with a wheel to one for turning, chooses its actions and saves
- **THEN** the file has the actions and no `wheel` for it

#### Scenario: Trying before saving
- **WHEN** the user has chosen another button, goes to the game without saving and touches the ring
- **THEN** the wheel uses the new button

### Requirement: Finding the wheel
The list of ready-made functions SHALL begin with "Radial menu". Choosing it SHALL open the page for a new function that is for a radial menu already and has a name. Leaving that page with nothing changed SHALL NOT count as a change.

#### Scenario: From the list
- **WHEN** the user adds a function to a game, chooses "Radial menu", records Tab and ends the page
- **THEN** the menu of the game has the function "Radial menu", which opens with Tab

#### Scenario: Left again
- **WHEN** the user chooses "Radial menu" and closes the window at once
- **THEN** the window closes without asking about changes

### Requirement: Button that opens the wheel
The user SHALL be able to record any single key, also Shift, Ctrl or Alt alone, and to choose each button of the mouse and of an Xbox controller from a list. If a gamepad button is chosen and the user has not chosen what points, the right stick SHALL point. On Windows, the page SHALL say that a button or a stick of a controller needs the driver ViGEmBus, as long as one is chosen, and the list SHALL have the five buttons that a mouse has there.

#### Scenario: Middle mouse button
- **WHEN** the user chooses "Middle mouse button"
- **THEN** the wheel has `hold = "BTN_MIDDLE"` and points with the cursor

#### Scenario: Left bumper
- **WHEN** the user chooses "LB"
- **THEN** the wheel has `hold = "BTN_TL"`, and the page shows that the right stick points, and on Windows that this needs the driver

#### Scenario: Alt alone
- **WHEN** the user records the button, presses the left Alt key and lets it go
- **THEN** the wheel has `hold = "KEY_LEFTALT"`

#### Scenario: Two keys
- **WHEN** the user records the button and presses Ctrl and Q together
- **THEN** the window says that a radial menu has one key, and goes on recording

#### Scenario: Another button from the file on Windows
- **WHEN** the file has a wheel with `hold = "BTN_TASK"`, and the user opens its page on Windows
- **THEN** the page shows it as chosen, and saving keeps it

### Requirement: Functions with a wheel
The list SHALL show a function with a wheel like the others and name its button. Changing something else SHALL keep the wheel with its comments and with settings that this version does not know. On Windows, the list SHALL say of a wheel with a button or a stick of a controller that it needs the driver ViGEmBus.

#### Scenario: Renamed
- **WHEN** the user renames a function with a wheel and saves
- **THEN** the file has the new title, and `wheel` is unchanged with its comments

#### Scenario: File on Windows
- **WHEN** the file has one wheel with Tab and one with `hold = "BTN_TL"`, and the window is used on Windows
- **THEN** the list names both buttons, and for the second one that it needs ViGEmBus, and saving keeps both
