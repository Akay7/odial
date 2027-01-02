## ADDED Requirements

### Requirement: Functions without the picture
While a function with `show = false` is open or used with a held key, odial SHALL tell the display that nothing is to be shown, and SHALL NOT read its value. The function itself SHALL work as others. For the menu, and for other functions, only `show` of the app and of the display SHALL count.

#### Scenario: Opened from the menu
- **WHEN** the user opens a function with `show = false` from the menu
- **THEN** the dial leaves the screen, and turning or pointing works

#### Scenario: Back to the menu
- **WHEN** the user then presses the centre
- **THEN** the menu is on the screen

#### Scenario: With a held key
- **WHEN** the menu is on the screen, and the user holds the key of a function with `show = false`, turns, and lets the key go
- **THEN** the dial is off the screen from the first turning until then, and shows the menu again
