# Spec Delta

## ADDED Requirements

### Requirement: Key of a function
A function that can be turned SHALL accept `modifier` with "shift", "ctrl" or "alt", also in a group. The system SHALL reject it for a group itself and for a function without a rotation action, and SHALL reject the same key twice in one menu with its groups. No built-in function SHALL have a key.

#### Scenario: Volume with Shift
- **WHEN** the function Volume has `modifier = "shift"`
- **THEN** it is in the menu as before, and also used while Shift is held

#### Scenario: Same key twice
- **WHEN** two functions of one menu have `modifier = "ctrl"`
- **THEN** the configuration is rejected, and the message names the key and both functions

#### Scenario: Same key in two menus
- **WHEN** a function for one application and one for all others have the same key
- **THEN** both are accepted

#### Scenario: Key of a later version
- **WHEN** a function has `modifier = "hyper"`
- **THEN** the function works from the menu, and the line is named as skipped
