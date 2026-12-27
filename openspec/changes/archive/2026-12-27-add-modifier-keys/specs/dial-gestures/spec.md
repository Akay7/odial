# Spec Delta

## ADDED Requirements

### Requirement: Turning with a held key
While the dial is on and exactly one of Shift, Ctrl and Alt is held, turning on the ring SHALL use the function that has this key, with its own threshold, whatever the dial shows. The dial SHALL then show this function as if it was open, and the menu SHALL select nothing. If no function has the held key, or if several keys are held, the dial SHALL work as without them.

#### Scenario: From the menu
- **WHEN** the menu is on the screen, Volume has the key Shift, and the user holds Shift and turns
- **THEN** the volume changes, the dial shows Volume with its value, and nothing is selected in the menu

#### Scenario: From another function
- **WHEN** Scroll is open, and the user holds Shift and turns
- **THEN** the volume changes instead

#### Scenario: Closed dial
- **WHEN** the dial is on but closed, and the user holds Shift and turns
- **THEN** the dial appears with Volume, and the volume changes from the first step on

#### Scenario: Pressed during a touch
- **WHEN** the finger already turns Scroll and the user then presses Shift
- **THEN** the next steps change the volume, and degrees collected for Scroll do not count for it

#### Scenario: Two keys
- **WHEN** the user holds Ctrl and Shift, and only Shift has a function
- **THEN** the dial works as without a key

### Requirement: Letting the key go
When the key is released, the dial SHALL show again what it showed before the key was used, and SHALL leave the screen if it was closed. The rest of the touch SHALL do nothing without a key. A dial that has been shown for a key SHALL hide after the usual time without a touch, also while the key is still held.

#### Scenario: Back to the menu
- **WHEN** the user has turned with Shift over a menu with a selected function, and releases Shift
- **THEN** the menu is back with the same selection

#### Scenario: Finger still on the ring
- **WHEN** Shift is released before the finger, and the finger goes on turning
- **THEN** nothing is selected and no action runs until the next touch

#### Scenario: Finger first
- **WHEN** the finger lifts and touches the ring again while Shift is held all the time
- **THEN** the function for Shift stays on the screen and goes on

### Requirement: Which menu has the function
The function for a key SHALL come from the menu of the active application, including its groups. If none there has the key, it SHALL come from the menu for all other applications.

#### Scenario: Application without the key
- **WHEN** Volume in the menu for all other applications has the key Shift, and an application with its own menu without this key is active
- **THEN** holding Shift and turning changes the volume there, too

#### Scenario: Application with the key
- **WHEN** Zoom in the menu of the active application has the key Shift as well
- **THEN** holding Shift and turning uses Zoom

### Requirement: Centre with a held key
The centre SHALL work as without a key, and on what the dial showed before the key was used.

#### Scenario: Press
- **WHEN** a function is selected in the menu, and the user presses the centre while holding Shift
- **THEN** the selected function opens
