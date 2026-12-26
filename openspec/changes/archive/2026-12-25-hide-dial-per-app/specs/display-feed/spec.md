## ADDED Requirements

### Requirement: Applications without the picture
While the active application has `show = false`, odial SHALL tell the display that nothing is to be shown, and SHALL NOT read any values for it.

#### Scenario: Turning in a game
- **WHEN** the active application has `show = false`, and the user turns the dial
- **THEN** the action happens, and nothing appears on the screen

#### Scenario: Another application
- **WHEN** the user changes to an application that shows the dial and uses it
- **THEN** the dial appears
