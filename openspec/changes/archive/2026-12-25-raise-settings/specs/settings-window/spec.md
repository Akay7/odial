## ADDED Requirements

### Requirement: Menu after a click on the dial
When a click on the dial brings the open window to the front, the window SHALL change to the menu that it would open on now. If it already has that menu, it SHALL stay as it is, for example with an open group. Changes that are not saved SHALL stay in it.

#### Scenario: Another app
- **WHEN** the window shows the menu for Firefox, and the user changes to GIMP, which has a menu of its own, and clicks on the dial
- **THEN** the window is in front and shows the menu for GIMP

#### Scenario: Without a click on the dial
- **WHEN** the user changes to GIMP and back to the window, for example with the task bar
- **THEN** the window still shows the menu for Firefox

### Requirement: Clicks on the dial that leave the menu alone
A click while the window is the active one already SHALL NOT change its menu, and neither SHALL one on a desktop where it cannot be brought to the front. While the form for a function or a group's name is open, or a wrong time is entered, the window SHALL stay where it is and say what to finish first.

#### Scenario: Window already in front
- **WHEN** the user has chosen another menu in the window, which is the active one, and clicks on the dial
- **THEN** the window keeps that menu

#### Scenario: Function being entered
- **WHEN** the user is entering a function for Firefox, changes to GIMP and clicks on the dial
- **THEN** the window still shows what was entered
