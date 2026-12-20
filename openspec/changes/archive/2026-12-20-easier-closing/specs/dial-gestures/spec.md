## MODIFIED Requirements

### Requirement: Function menu
With several functions, or a single one that has only a press action, the dial SHALL show a menu: the ring SHALL be divided clockwise from the top into equal slices, at least as many as configured. Touching a slice SHALL select its function, or none if the slice is empty. The selection SHALL remain after the finger lifts, and SHALL return to the earlier one if another finger joins.

#### Scenario: Select
- **WHEN** there are 3 functions and 4 slices and the finger touches the second slice
- **THEN** the second function is selected and no action runs

#### Scenario: Empty slice
- **WHEN** the finger moves to the fourth slice
- **THEN** no function is selected

### Requirement: Centre press
A touch that starts and ends on the centre button SHALL be a press and go one step. A closed dial opens. A menu opens the selected function, or runs its press action if it has one, after which nothing is selected; without a selection it closes the dial. An open function goes back to the menu, with nothing selected. A single function that can be turned runs its press action, if any, and closes the dial. The dial SHALL stay switched on.

#### Scenario: Open and close
- **WHEN** a function is selected and the centre is pressed
- **THEN** rotation runs that function's actions until the centre is pressed again, which shows the menu with nothing selected

#### Scenario: Out of a function
- **WHEN** the centre is pressed twice while a function is open
- **THEN** the first press shows the menu, and the second closes the dial

#### Scenario: Press action
- **WHEN** the selected function has a press action and the centre is pressed
- **THEN** the action runs, and the menu stays with nothing selected, so that the next press closes the dial

#### Scenario: Wobble
- **WHEN** the finger drifts slightly over the edge of the button during a press
- **THEN** it is still a press

#### Scenario: Not a press
- **WHEN** the finger clearly leaves the button before lifting, slides onto it from the ring, or is joined by another finger
- **THEN** it is not a press

#### Scenario: Nothing selected
- **WHEN** the centre is pressed in a menu without a selection
- **THEN** nothing runs, and the dial closes

#### Scenario: Single press function
- **WHEN** the only function has just a press action, and the centre of the closed dial is pressed twice
- **THEN** the dial opens and closes, and the action does not run unless the function was selected on the ring in between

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
- **WHEN** there is one function, which can be turned, and a finger turns on the closed dial
- **THEN** the dial opens and the function's actions run

#### Scenario: Two-finger scrolling
- **WHEN** one finger lands on the ring of a closed dial and a second one follows
- **THEN** the dial is closed again

## ADDED Requirements

### Requirement: Hiding when unused
Unless it is switched off in the configuration, the system SHALL take the dial off the screen when no finger has touched the dial for the configured time. Touches elsewhere SHALL NOT postpone this, and a finger on the dial SHALL prevent it. The dial SHALL stay switched on.

#### Scenario: Working with the pointer
- **WHEN** the dial is open and the user keeps moving the pointer with the touchpad
- **THEN** the dial still disappears

#### Scenario: Finger resting on the dial
- **WHEN** a finger stays on the dial longer than that time
- **THEN** the dial stays on the screen, and the time starts when the finger lifts

#### Scenario: Idle later
- **WHEN** the dial has hidden and the idle timeout passes
- **THEN** the dial switches off

### Requirement: Hidden dial
A hidden dial SHALL behave like a closed one, except that it keeps an open function and shows it again when it opens. If a second finger joins the touch that brought it back, it SHALL hide again and still keep that function.

#### Scenario: Menu
- **WHEN** a function is selected in the menu and the dial hides
- **THEN** pressing the centre shows the menu with nothing selected

#### Scenario: Open function
- **WHEN** the dial hides while a function is open, and a finger then turns on the ring
- **THEN** the dial appears with that function, and its actions run

#### Scenario: Centre of a hidden function
- **WHEN** the dial hides while a function is open, and the centre is pressed
- **THEN** the dial shows that function, and nothing else happens
