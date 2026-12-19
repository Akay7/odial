# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Centre press
A touch that starts and ends on the centre button SHALL be a press. In an open menu it SHALL open the selected function, if that can be turned. Otherwise it SHALL close the dial, and run the press action of the selected function or of a single function, if it has one. A press on a closed dial SHALL only open it.

#### Scenario: Open and close
- **WHEN** a function is selected and the centre is pressed
- **THEN** rotation runs that function's actions until the centre is pressed again, which closes the dial

#### Scenario: Press action
- **WHEN** the selected function has a press action
- **THEN** the press runs it and closes the dial

#### Scenario: Wobble
- **WHEN** the finger drifts slightly over the edge of the button during a press
- **THEN** it is still a press

#### Scenario: Not a press
- **WHEN** the finger clearly leaves the button before lifting, slides onto it from the ring, or is joined by another finger
- **THEN** it is not a press

#### Scenario: Nothing selected
- **WHEN** the centre is pressed in a menu without a selection
- **THEN** nothing runs, and the dial closes
