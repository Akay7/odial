# settings-window Specification Delta

## MODIFIED Requirements

### Requirement: Button that opens the wheel
The user SHALL be able to record any single key, also Shift, Ctrl or Alt alone, and to choose each button of the mouse and, on Linux, of an Xbox controller from a list. If a gamepad button is chosen and the user has not chosen what points, the right stick SHALL point. On Windows, the list SHALL have the five buttons that a mouse has there, and the page SHALL offer buttons and sticks of a controller only if the wheel has them, and then say that it does nothing there.

#### Scenario: Middle mouse button
- **WHEN** the user chooses "Middle mouse button"
- **THEN** the wheel has `hold = "BTN_MIDDLE"` and points with the cursor

#### Scenario: Left bumper
- **WHEN** the user chooses "LB" on Linux
- **THEN** the wheel has `hold = "BTN_TL"`, and the page shows that the right stick points

#### Scenario: Alt alone
- **WHEN** the user records the button, presses the left Alt key and lets it go
- **THEN** the wheel has `hold = "KEY_LEFTALT"`

#### Scenario: Two keys
- **WHEN** the user records the button and presses Ctrl and Q together
- **THEN** the window says that a radial menu has one key, and goes on recording

#### Scenario: Another button from the file on Windows
- **WHEN** the file has a wheel with `hold = "BTN_TASK"`, and the user opens its page on Windows
- **THEN** the page shows it as chosen, and saving keeps it

#### Scenario: Controller from the file on Windows
- **WHEN** the file has a wheel with `hold = "BTN_TL"`, and the user opens its page on Windows and chooses the middle mouse button
- **THEN** the page first shows LB and the right stick and says that this does nothing there, and afterwards shows neither of them and points with the cursor

### Requirement: Functions with a wheel
The list SHALL show a function with a wheel like the others and name its button. Changing something else SHALL keep the wheel with its comments and with settings that this version does not know. On Windows, the list SHALL say of a wheel with a button or a stick of a controller that it only works on Linux.

#### Scenario: Renamed
- **WHEN** the user renames a function with a wheel and saves
- **THEN** the file has the new title, and `wheel` is unchanged with its comments

#### Scenario: File on Windows
- **WHEN** the file has one wheel with Tab and one with `hold = "BTN_TL"`, and the window is used on Windows
- **THEN** the list names both buttons, and for the second one that it only works on Linux, and saving keeps both
