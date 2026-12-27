# Spec Delta

## ADDED Requirements

### Requirement: Choosing the key of a function
For each function that can be turned, the window SHALL offer to use it while Shift, Ctrl or Alt is held, or with no key. The list of functions SHALL show the key. A key that another function of the same menu has, also in a group, SHALL be refused with the name of that function. On Linux, the window SHALL say which version of KDE Plasma this needs.

#### Scenario: Volume with Shift
- **WHEN** the user chooses Shift for Volume and saves
- **THEN** the file has `modifier = "shift"` for it, differs in nothing else, and the list shows Shift beside Volume

#### Scenario: No key again
- **WHEN** the user takes the key away and saves
- **THEN** the file is as it was before

#### Scenario: Key in use
- **WHEN** Volume has the key Shift, and the user chooses Shift for Zoom in the same menu
- **THEN** the window says that Volume has this key, and Zoom does not get it

#### Scenario: Trying it
- **WHEN** the user has chosen a key and not saved yet
- **THEN** the key already works on the dial, as every other change in the window

#### Scenario: Turning taken away
- **WHEN** the user changes a function with a key so that it only has a press action
- **THEN** its key goes, too
