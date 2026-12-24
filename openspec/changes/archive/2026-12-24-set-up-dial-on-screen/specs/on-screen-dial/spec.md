## ADDED Requirements

### Requirement: Switched off picture
While `show` is false, the display SHALL NOT put anything on the screen, and the dial on the touchpad SHALL work as without a display. A reload SHALL apply a change of `show` at once.

#### Scenario: Off
- **WHEN** `show` is false and the user switches the dial on and turns it
- **THEN** the light is on and the function's actions run, but nothing appears on the screen

#### Scenario: Switched off while it is shown
- **WHEN** the dial is on the screen and the user saves with it switched off
- **THEN** it leaves the screen, and the light stays on

#### Scenario: Switched on again
- **WHEN** the user saves with it switched on again and touches the ring
- **THEN** the dial appears
