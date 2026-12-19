# Spec Delta

## MODIFIED Requirements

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
