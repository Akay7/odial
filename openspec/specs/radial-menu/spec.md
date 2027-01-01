# radial-menu Specification

## Purpose

Lets the ring of the dial hold a button and point in the radial menu that an app or game shows, and choose with the lift.

## Requirements

### Requirement: Holding and pointing
On KDE Plasma, while a function for a radial menu of an app or game, in short a wheel, is active and the dial is on, a touch on the ring SHALL press the button of the wheel and keep it down until the finger lifts. 150 ms after the touch, the system SHALL begin to point in the direction of the finger from the centre of the dial, and SHALL follow it until the lift. After the button is released, nothing SHALL point anywhere any more.

#### Scenario: Picking an entry
- **WHEN** the wheel has the button Tab, and the finger touches the ring, moves to the right side and lifts
- **THEN** Tab is pressed once, the game gets a movement to the right while it is down, and Tab is released with the lift

#### Scenario: Short touch
- **WHEN** the finger lifts after 100 ms
- **THEN** the button is pressed and released, and nothing has pointed anywhere

#### Scenario: Across the centre
- **WHEN** the finger slides from the right side into the centre
- **THEN** the button stays down, and the last direction stays

### Requirement: Pointing with the cursor
With `cursor`, the system SHALL put the cursor at the distance `reach` from the middle of the active window, in the direction of the finger. The place SHALL only depend on that direction, and not on how the finger got there.

#### Scenario: Several turns
- **WHEN** the finger goes around the ring several times, sometimes fast and sometimes slowly, and stops at the top
- **THEN** the cursor is straight above the middle of the window, at the distance `reach`

#### Scenario: Second screen
- **WHEN** the game fills the right one of two screens
- **THEN** the cursor stays around the middle of that screen

### Requirement: Pointing with the mouse
With `mouse`, the system SHALL move the mouse by the distance `reach` in the direction of the finger, and for another direction by the difference, each within 0.2 s. These movements SHALL NOT be accelerated, and the settings of other mice SHALL NOT change. If the acceleration cannot be switched off, the log SHALL say so and the wheel SHALL work nevertheless.

#### Scenario: Back to the same direction
- **WHEN** the finger goes around the ring several times at different speeds and returns to where it began
- **THEN** all movements together are as if it had stayed there

### Requirement: Bringing the cursor back
With `mouse` and `back = true`, the system SHALL move the mouse back by as much as it has moved it, 60 ms after the button is released or at once if the ring is touched again before. Without that setting, if the user has left the screen, or if a reload replaces the virtual mouse, it SHALL NOT.

#### Scenario: Pie menu at the cursor
- **WHEN** an app opens its menu at the cursor, and the user picks an entry of it on the right
- **THEN** the cursor is where it was before the touch, and the button was released while it was on the right

#### Scenario: Game
- **WHEN** the wheel has `aim = "mouse"` and no `back`
- **THEN** nothing moves after the button is released

### Requirement: Pointing with a stick
With `right-stick` or `left-stick`, the system SHALL push that stick of a virtual gamepad all the way in the direction of the finger. It SHALL let it go back to the middle only after the button is released, so that the game still knows the direction then.

#### Scenario: Left bumper
- **WHEN** the wheel has the button `BTN_TL`, and the finger moves to the right side and lifts
- **THEN** the left bumper is pressed, the right stick is pushed to the right, the bumper is released, and then the stick is in the middle again

#### Scenario: Left trigger
- **WHEN** the wheel has the button `BTN_TL2`
- **THEN** the left trigger is pulled all the way while the finger is on the ring

#### Scenario: Next touch at once
- **WHEN** the finger touches the ring again right after the lift
- **THEN** the stick is in the middle before the button is pressed again

### Requirement: Virtual gamepad
The system SHALL have a virtual gamepad as long as the configuration in use has a wheel with a button or a stick of a gamepad, and the user is at the screen. Otherwise there SHALL be none. It SHALL stay when another window becomes active.

#### Scenario: Game starts later
- **WHEN** odial runs with such a configuration and the game starts
- **THEN** the game finds the gamepad

#### Scenario: Only keys and the cursor
- **WHEN** all wheels have keys or mouse buttons and point with the cursor or the mouse
- **THEN** there is no gamepad

### Requirement: Letting go in every case
The system SHALL release the button and the stick also when a second finger touches, the dial is switched off, the functions or the virtual devices change, another user comes to the screen, or odial ends. The rest of that touch SHALL do nothing.

#### Scenario: Another window
- **WHEN** the wheel is open and another window becomes active
- **THEN** the button is released, and moving the finger on does nothing

#### Scenario: Reload without the gamepad
- **WHEN** the left bumper holds the wheel open, and a new configuration has no wheel for a gamepad
- **THEN** the button is released before the gamepad goes, and odial runs on

#### Scenario: Stopped
- **WHEN** odial is stopped or killed while the wheel is open
- **THEN** the button does not stay down, and the stick does not stay pushed

### Requirement: Wheel beside the rest of the dial
A touch of the ring with a wheel SHALL bring the dial to the screen and keep it there as with other functions, unless the dial is switched off for that function, for that app or for all. The centre SHALL work as for other functions. While the wheel is open, functions for held keys SHALL NOT be used.

#### Scenario: Dial on the screen
- **WHEN** the dial has left the screen, and the finger touches the ring with a wheel
- **THEN** the dial is on the screen, and the button of the wheel is pressed

#### Scenario: Switched off for the app
- **WHEN** the app has `show = false`, and the finger touches the ring with a wheel
- **THEN** the button of the wheel is pressed, and the dial does not come to the screen

#### Scenario: Two-finger scrolling
- **WHEN** the dial has left the screen, one finger touches the ring with a wheel, and a second one joins it
- **THEN** the button of the wheel is released, and the dial leaves the screen again

#### Scenario: Wheel in a menu
- **WHEN** the menu of a game has a wheel and another function, and the user opens the wheel and touches the ring
- **THEN** the dial stays on the screen, and the button of the wheel is pressed

#### Scenario: Back to the menu
- **WHEN** the user has opened a wheel from the menu, used it and presses the centre
- **THEN** the dial shows the menu

#### Scenario: Wheel with Alt
- **WHEN** the button of the wheel is the left Alt key, and a function for all apps has the key Alt
- **THEN** the finger on the ring opens the wheel and does not use that function

### Requirement: Wheel on Windows
On Windows, the log SHALL say once that functions with a wheel do nothing there, and the rest of the configuration SHALL work.

#### Scenario: Same file
- **WHEN** a configuration with a wheel is used on Windows
- **THEN** odial starts, the log names the function, and the other functions work
