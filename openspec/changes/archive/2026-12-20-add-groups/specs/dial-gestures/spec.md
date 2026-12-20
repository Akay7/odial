## MODIFIED Requirements

### Requirement: Centre press
A touch that starts and ends on the centre button SHALL be a press and go one step. A closed dial opens. A menu opens the selected function, or runs its press action if it has one, after which nothing is selected; without a selection it closes the dial, or goes back to the main menu from a group. An open function goes back to the menu, with nothing selected. A single function that can be turned runs its press action, if any, and closes the dial. The dial SHALL stay switched on.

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

### Requirement: Groups
A press on a selected group SHALL show a menu of the group's functions with nothing selected. That menu SHALL work like the main one, even if it has only one function. An open function of a group SHALL go back to the group. Closing the dial, switching it off and another profile SHALL forget the group, and so SHALL hiding, unless a function of the group is open.

#### Scenario: In and out
- **WHEN** a group is selected and the centre is pressed, a function of the group is selected, opened and turned, and the centre is then pressed three times
- **THEN** that function's actions run, and the presses show the group, show the main menu and close the dial

#### Scenario: Program in a group
- **WHEN** a function with a press action is selected in a group and the centre is pressed
- **THEN** the action runs, and the group stays with nothing selected

#### Scenario: One function
- **WHEN** a group has a single function, which can be turned, and the group is opened
- **THEN** turning only selects it, until the centre opens it

#### Scenario: Hidden
- **WHEN** the dial hides while a group is shown and no function is open
- **THEN** it shows the main menu when it opens again

#### Scenario: Hidden with a function open
- **WHEN** the dial hides while a function of a group is open
- **THEN** the next touch of the ring goes on turning that function
