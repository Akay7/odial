## ADDED Requirements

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
