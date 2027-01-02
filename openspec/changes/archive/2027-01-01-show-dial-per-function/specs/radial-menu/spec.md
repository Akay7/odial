## MODIFIED Requirements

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
