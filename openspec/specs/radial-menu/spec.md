# radial-menu Specification

## Purpose

Lets the ring of the dial hold a button and point in the radial menu that an app or game shows, and choose with the lift.

## Requirements

### Requirement: Holding and pointing
On KDE Plasma and on Windows, while a function for a radial menu of an app or game, in short a wheel, is active and the dial is on, a touch on the ring SHALL press the button of the wheel and keep it down until the finger lifts. 150 ms after the touch, the system SHALL begin to point in the direction of the finger from the centre of the dial, and SHALL follow it until the lift. After the button is released, nothing SHALL point anywhere any more.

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
With `cursor`, the system SHALL put the cursor at the distance `reach` from the middle of the active window, in the direction of the finger. The place SHALL only depend on that direction, and not on how the finger got there. On Windows, `reach` SHALL be larger on a screen with a larger scale, as the text there is.

#### Scenario: Several turns
- **WHEN** the finger goes around the ring several times, sometimes fast and sometimes slowly, and stops at the top
- **THEN** the cursor is straight above the middle of the window, at the distance `reach`

#### Scenario: Second screen
- **WHEN** the game fills the right one of two screens
- **THEN** the cursor stays around the middle of that screen

#### Scenario: Scaled screen on Windows
- **WHEN** the screen of the game has a scale of 250 %, and `reach` is 100
- **THEN** the cursor is 250 pixels from the middle of the window

### Requirement: Pointing with the mouse
With `mouse`, the system SHALL move the mouse by `reach` in the direction of the finger, and for another direction by the difference, each within 0.2 s. It SHALL go less far only at the edge of Blender on Windows. Neither a visible cursor nor the movements that a game reads SHALL be accelerated, and other mice SHALL keep their settings. On Windows, `reach` SHALL grow with the scale for a visible cursor. If KDE Plasma cannot switch acceleration off, the log SHALL say so and the wheel SHALL work.

#### Scenario: Back to the same direction
- **WHEN** the finger goes around the ring several times at different speeds and returns to where it began
- **THEN** all movements together are as if it had stayed there

#### Scenario: Game that hides the cursor on Windows
- **WHEN** a game hides the cursor and reads the movements of the mouse, `reach` is 150, and the finger points to the right
- **THEN** the movements that it reads are 150 to the right together, whatever the scale and the acceleration are

### Requirement: Bringing the cursor back
With `mouse` and `back = true`, the system SHALL move the mouse back by as much as it has moved it, 60 ms after the button is released or at once if the ring is touched again before. Without that setting, if the user has left the screen, or if a reload replaces the virtual mouse, it SHALL NOT.

#### Scenario: Pie menu at the cursor
- **WHEN** an app opens its menu at the cursor, and the user picks an entry of it on the right
- **THEN** the cursor is where it was before the touch, and the button was released while it was on the right

#### Scenario: Game
- **WHEN** the wheel has `aim = "mouse"` and no `back`
- **THEN** nothing moves after the button is released

#### Scenario: Edge of the screen on Windows
- **WHEN** the menu opens close to the edge of the screen, and the cursor cannot go all the way
- **THEN** it is nevertheless where it was before the touch

### Requirement: Pointing with a stick
On KDE Plasma, with `right-stick` or `left-stick`, the system SHALL push that stick of a virtual gamepad all the way in the direction of the finger. It SHALL let it go back to the middle only after the button is released, so that the game still knows the direction then.

#### Scenario: Left bumper
- **WHEN** the wheel has the button `BTN_TL`, and the finger moves to the right side and lifts
- **THEN** the left bumper is pressed, the right stick is pushed to the right, the bumper is released, and then the stick is in the middle again

#### Scenario: Left trigger
- **WHEN** the wheel has the button `BTN_TL2`
- **THEN** the left trigger is pulled all the way while the finger is on the ring

#### Scenario: Next touch at once
- **WHEN** the finger touches the ring again right after the lift
- **THEN** the stick is in the middle before the button is pressed again

### Requirement: Letting go in every case
The system SHALL release the button and the stick also when a second finger touches, the dial is switched off, another program comes to the front, the functions or the virtual devices change, another user comes to the screen, or odial ends. The rest of that touch SHALL do nothing.

#### Scenario: Another window
- **WHEN** the wheel is open and the window of another program becomes active, also if that has the same functions
- **THEN** the button is released, and moving the finger on does nothing

#### Scenario: Reload without the gamepad
- **WHEN** the left bumper holds the wheel open, and a new configuration has no wheel for a gamepad
- **THEN** the button is released before the gamepad goes, and odial runs on

#### Scenario: Stopped
- **WHEN** odial is stopped while the wheel is open
- **THEN** the button does not stay down, unless Windows refuses the release at that moment, and the stick does not stay pushed

#### Scenario: Killed
- **WHEN** odial is killed on KDE Plasma while the wheel is open
- **THEN** its button and the stick are released at once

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

### Requirement: Certain release on Windows
On Windows, if it is not certain that a key or a mouse button of a wheel was released, because a prompt or a program with more rights is in front, the system SHALL release it as soon as Windows takes that. If odial has ended before, it SHALL release the buttons of all wheels in its configuration file that work on Windows and are down when it starts again and its user is at the screen. Until then, pressing the button itself also ends it.

#### Scenario: Prompt for an administrator
- **WHEN** Windows asks for an administrator while the wheel is open, the finger lifts, and the user then answers the prompt
- **THEN** the button is up when the window before is active again

#### Scenario: Program of Windows
- **WHEN** the finger lifts while a program is in front about which Windows tells nothing, and the user then goes back to the game
- **THEN** the button is up, and if it was up already, the game gets nothing

#### Scenario: Killed on Windows
- **WHEN** odial is killed while the wheel is open, and is started again after that
- **THEN** the button is released

#### Scenario: Nothing held
- **WHEN** odial starts and no button of a wheel is down
- **THEN** it sends nothing

#### Scenario: Key of a wheel that does nothing
- **WHEN** a wheel has Tab and `aim = "right-stick"`, and the user holds Tab while odial starts
- **THEN** odial does not release it, because it never holds that one

### Requirement: Gamepad only on KDE Plasma
On KDE Plasma, the system SHALL have a virtual gamepad as long as the configuration in use has a wheel with a button or a stick of a gamepad, and the user is at the screen. Otherwise there SHALL be none. It SHALL stay when another window becomes active. On Windows, there SHALL never be one, and odial SHALL NOT use a driver of somebody else for it.

#### Scenario: Game starts later
- **WHEN** odial runs with such a configuration and the game starts
- **THEN** the game finds the gamepad

#### Scenario: Only keys and the cursor
- **WHEN** all wheels have keys or mouse buttons and point with the cursor or the mouse
- **THEN** there is no gamepad

### Requirement: What works on Windows
On Windows, a wheel SHALL work with every key that Windows can hold and with the five buttons of a mouse, and point with the cursor or the mouse. One with a button or a stick of a controller, or with a key that Windows cannot hold, such as one for the brightness, SHALL do nothing. The log SHALL name each such function and its app once with the reason, and the rest of the configuration SHALL work.

#### Scenario: Same file
- **WHEN** a configuration has one wheel with Tab and one with the left bumper
- **THEN** odial starts, the one with Tab works, and the log names the other one and says that odial has no controller on Windows

#### Scenario: Key with a stick
- **WHEN** the wheel has the button Q and `aim = "left-stick"`, and the finger touches the ring
- **THEN** Q is not pressed

### Requirement: Blender at the edge of its window
Close to an edge, Blender moves its View menu into its window. With `mouse` on Windows, the system SHALL then point from the middle of that menu, and the mouse SHALL NOT leave the window. The button SHALL go down while the cursor is still at its place, because that decides which part of Blender opens its menu.

#### Scenario: In a corner
- **WHEN** the cursor is in any corner of the 3D view of Blender in full screen, the user opens View, touches the ring at the top, slides to any entry and lifts
- **THEN** Blender takes the entry in the direction of the finger, and the cursor is back in the corner

#### Scenario: Short touch at the edge
- **WHEN** the finger lifts while the mouse is still on its way
- **THEN** Blender takes the entry in the direction of the finger, or none after a very short touch

#### Scenario: Partly off the screen
- **WHEN** a part of Blender's window is beyond the edge of the screen, the cursor is close to that edge, and the middle of the menu is on the screen
- **THEN** Blender takes the entry in the direction of the finger, or none if the mouse cannot go far enough

#### Scenario: Long way
- **WHEN** `reach` is larger than the room that Blender's window has in the direction of the finger
- **THEN** the mouse goes less far in the same direction

#### Scenario: Other app
- **WHEN** another app is in front, and the cursor is close to an edge of its window
- **THEN** the mouse goes around the place where the cursor was
