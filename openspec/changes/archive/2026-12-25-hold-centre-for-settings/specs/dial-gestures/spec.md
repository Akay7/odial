## MODIFIED Requirements

### Requirement: Centre press
A touch that starts and ends on the centre button within a second SHALL be a press and go one step. A closed dial opens. A menu opens the selected function, or runs its press action if it has one, after which nothing is selected; without a selection it closes the dial, or goes back to the main menu from a group. An open function goes back to the menu, with nothing selected. A single function that can be turned runs its press action, if any, and closes the dial. The dial SHALL stay switched on.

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

## ADDED Requirements

### Requirement: Holding the centre
While the dial is on, a touch that started on the centre button and has stayed on it for a second SHALL open the settings, without waiting for the lift. It SHALL NOT be a press, and SHALL leave the dial, its selection and an open function as they are. The rest of that touch SHALL do nothing, and the pointer SHALL be held until it ends.

#### Scenario: Hold
- **WHEN** a finger rests on the centre for a second without any further touchpad event
- **THEN** the settings open once, and nothing happens when the finger lifts

#### Scenario: Function selected
- **WHEN** a function with a press action is selected in the menu, and the finger holds the centre
- **THEN** the settings open, the action does not run, and the function is still selected

#### Scenario: Closed dial
- **WHEN** the dial is on but closed, and the finger holds the centre
- **THEN** the settings open, and the dial stays closed

#### Scenario: Not a hold
- **WHEN** the finger clearly leaves the centre within the second, slides onto it from the ring, or is joined by another finger
- **THEN** the settings do not open

#### Scenario: Dial off
- **WHEN** the dial is off and a finger holds the place of the centre
- **THEN** nothing happens
