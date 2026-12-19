# Spec Delta

## MODIFIED Requirements

### Requirement: Centre press
A touch that starts and ends on the centre button SHALL be a press. In an open menu it SHALL open the selected function, or run its press action if it has one, and SHALL NOT close the dial. With a function open it SHALL close the dial. With a single function it SHALL run that function's press action, if any, and close the dial. A press on a closed dial SHALL only open it.

#### Scenario: Open and close
- **WHEN** a function is selected and the centre is pressed
- **THEN** rotation runs that function's actions until the centre is pressed again, which closes the dial

#### Scenario: Press action
- **WHEN** the selected function has a press action
- **THEN** the press runs it and the menu stays

#### Scenario: Wobble
- **WHEN** the finger drifts slightly over the edge of the button during a press
- **THEN** it is still a press

#### Scenario: Not a press
- **WHEN** the finger clearly leaves the button before lifting, slides onto it from the ring, or is joined by another finger
- **THEN** it is not a press

#### Scenario: Nothing selected
- **WHEN** the centre is pressed in a menu without a selection
- **THEN** nothing runs, and the menu stays
