# dial-gestures Specification

## Purpose

Defines how single-finger touches on the touchpad operate the dial, and what the dial asks the rest of the system to do.

## Requirements

### Requirement: Switching by the corner icon
The system SHALL switch the dial on or off when a touch that started on the corner icon has stayed on it for the activation time. One touch SHALL switch at most once, and leaving the icon SHALL cancel it.

#### Scenario: Hold
- **WHEN** a finger rests on the icon for the activation time without any further touchpad event
- **THEN** the dial switches on, and the same gesture later switches it off

#### Scenario: Short touch or slide
- **WHEN** the finger lifts early, leaves the icon other than by a swipe to the centre, or slides onto it from elsewhere
- **THEN** nothing is switched

#### Scenario: Kept on the icon
- **WHEN** the finger stays on the icon long after the dial switched
- **THEN** the dial does not switch again

### Requirement: Idle switch-off
The system SHALL switch the dial off when no finger has touched for the idle timeout, if one is configured. A touch in progress SHALL prevent it.

#### Scenario: Idle
- **WHEN** the idle timeout passes after the last finger lifted
- **THEN** the dial switches off

#### Scenario: Finger resting
- **WHEN** a finger stays on the touchpad longer than the idle timeout
- **THEN** the dial stays on

### Requirement: Using the dial
While the dial is on, a touch that starts inside its circle SHALL operate it and the pointer SHALL be held until that touch ends or is cancelled. Touches that start elsewhere, or while the dial is off, SHALL do neither.

#### Scenario: Touch on the dial
- **WHEN** the dial is on and a finger touches the ring and lifts
- **THEN** the pointer is held at the touch and released at the lift

#### Scenario: Pointer crosses the dial
- **WHEN** a touch starts outside the dial and moves over it
- **THEN** the pointer is not held and no action runs

#### Scenario: Dial off
- **WHEN** the dial is off and a finger circles on it
- **THEN** nothing happens

### Requirement: Rotation
With an active function, each time the finger has turned by the function's threshold the system SHALL run its clockwise or counterclockwise action. Leftover degrees SHALL carry over within a touch. Turning back SHALL first undo the collected degrees.

#### Scenario: Steps
- **WHEN** the threshold is 30 degrees and the finger turns 75 degrees clockwise
- **THEN** the clockwise action runs twice, and 15 more degrees run it a third time

#### Scenario: Across the top
- **WHEN** the finger passes the top of the dial in either direction
- **THEN** rotation continues without a jump

#### Scenario: Through the centre
- **WHEN** the finger crosses the centre button during a rotation, however fast
- **THEN** the angle change across the centre is not counted, and degrees collected before it are kept

#### Scenario: Outside the ring
- **WHEN** the finger drifts outside the circle during a rotation
- **THEN** rotation continues

### Requirement: Function menu
With several functions, the ring SHALL be divided clockwise from the top into equal slices, at least as many as configured. Touching a slice SHALL select its function, or none if the slice is empty. The selection SHALL remain after the finger lifts, and SHALL return to the earlier one if another finger joins.

#### Scenario: Select
- **WHEN** there are 3 functions and 4 slices and the finger touches the second slice
- **THEN** the second function is selected and no action runs

#### Scenario: Empty slice
- **WHEN** the finger moves to the fourth slice
- **THEN** no function is selected

### Requirement: Centre press
A touch that starts and ends on the centre button SHALL be a press and go one step. A closed dial opens. A menu opens the selected function, or runs its press action if it has one; without a selection it closes the dial. An open function goes back to the menu, with nothing selected. A single function runs its press action, if any, and closes the dial. The dial SHALL stay switched on.

#### Scenario: Open and close
- **WHEN** a function is selected and the centre is pressed
- **THEN** rotation runs that function's actions until the centre is pressed again, which shows the menu with nothing selected

#### Scenario: Out of a function
- **WHEN** the centre is pressed twice while a function is open
- **THEN** the first press shows the menu, and the second closes the dial

#### Scenario: Press action
- **WHEN** the selected function has a press action and the centre is pressed
- **THEN** the action runs, and the menu and its selection stay

#### Scenario: Wobble
- **WHEN** the finger drifts slightly over the edge of the button during a press
- **THEN** it is still a press

#### Scenario: Not a press
- **WHEN** the finger clearly leaves the button before lifting, slides onto it from the ring, or is joined by another finger
- **THEN** it is not a press

#### Scenario: Nothing selected
- **WHEN** the centre is pressed in a menu without a selection
- **THEN** nothing runs, and the dial closes

### Requirement: Changing profile
When the functions change, the system SHALL drop the selection and any open function. A touch in progress SHALL stop operating the dial, and the pointer SHALL stay held until it ends. An identical profile SHALL change nothing.

#### Scenario: Window changes during a rotation
- **WHEN** another window with other functions becomes active while the finger is turning
- **THEN** no further action runs until a new touch

### Requirement: Switching off cleanly
Switching the dial off for any reason SHALL release the pointer if it is held, SHALL end a press without running it, and SHALL forget the selection and any open function.

#### Scenario: Driver stops during a rotation
- **WHEN** the driver shuts down while a finger is turning
- **THEN** the pointer is released and the dial switches off

### Requirement: Switching by a swipe
Unless it is switched off in the configuration, the system SHALL switch the dial on or off when a touch that started on the corner icon covers a fifth of the way to the centre of the touchpad within one second, at no more than 30 degrees from that direction and at least 12 degrees below the horizontal. The rest of that touch SHALL do nothing.

#### Scenario: Swipe to the centre
- **WHEN** a finger goes quickly from the icon to the centre of the touchpad
- **THEN** the dial switches on, and the same swipe later switches it off

#### Scenario: Swipe on to the dial
- **WHEN** the swipe goes on until it reaches the dial
- **THEN** the dial has switched once, and nothing is selected

#### Scenario: Other movements
- **WHEN** a finger leaves the icon along the top or the right edge, turns back early, takes longer than a second, is joined by another finger, or comes from elsewhere
- **THEN** nothing is switched

### Requirement: Opening and closing the dial
Switching on SHALL leave the dial closed. A closed dial SHALL open when the centre is pressed, without a selection, or when a finger touches the ring or reaches it from the centre; such a touch of the ring SHALL already select or turn. If a second finger joins the touch that opened the dial, it SHALL close again. Closing SHALL forget the selection and the open function, and SHALL leave the dial switched on.

#### Scenario: Only switched on
- **WHEN** the dial has been switched on and no finger has touched it yet
- **THEN** it is closed

#### Scenario: Opened with the centre
- **WHEN** the centre of a closed dial is pressed
- **THEN** the dial opens and shows its functions, with nothing selected and nothing run

#### Scenario: First touch
- **WHEN** a finger touches the second slice of a closed dial
- **THEN** the dial opens with the second function selected

#### Scenario: Single function
- **WHEN** there is one function and a finger turns on the closed dial
- **THEN** the dial opens and the function's actions run

#### Scenario: Two-finger scrolling
- **WHEN** one finger lands on the ring of a closed dial and a second one follows
- **THEN** the dial is closed again
