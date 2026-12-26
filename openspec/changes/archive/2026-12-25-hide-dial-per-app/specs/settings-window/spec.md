## ADDED Requirements

### Requirement: Switching the picture off for an app
The menu of an application SHALL have a switch for whether the dial appears on the screen for it. It SHALL be saved like the other changes to a menu, and mark the menu as not saved until then. While the picture is switched off for all applications, the switch SHALL NOT be usable.

#### Scenario: Game
- **WHEN** the user switches the picture off in the menu of a game and saves
- **THEN** its entry in the file has `show = false`, and nothing else has changed

#### Scenario: On again
- **WHEN** the user switches it on again
- **THEN** the menu has no changes that are not saved, if there are no others
