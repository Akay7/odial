## ADDED Requirements

### Requirement: Choosing whether a function shows the dial
The page for a function that turns or is for a radial menu SHALL have a switch for whether the dial is on the screen while the function is used. It SHALL be on for a new function, and SHALL NOT be usable while the dial is off for the app or for all. Only a change SHALL be written to the file.

#### Scenario: Switched off
- **WHEN** the user switches it off for one function and saves
- **THEN** the file has `show = false` for that function and for no other

#### Scenario: Switched on again
- **WHEN** the user switches it on again and saves
- **THEN** the setting is gone from the file

#### Scenario: Off for the app
- **WHEN** the dial is switched off for the app
- **THEN** the switch of its functions cannot be used
