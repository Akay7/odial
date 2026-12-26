# Spec Delta

## ADDED Requirements

### Requirement: Settings window above the dial on Windows
On Windows, the settings window SHALL be above the on-screen dial while it is the active window, and an ordinary window when another one becomes active.

#### Scenario: Overlap
- **WHEN** the settings window opens at the place of the dial
- **THEN** all of the settings window can be seen and used

#### Scenario: Dial appears later
- **WHEN** the settings window is the active one and the dial appears at the same place
- **THEN** the dial is below the settings window, and above all other windows

#### Scenario: Back to work
- **WHEN** the user activates another window
- **THEN** that window covers the settings window where they overlap, and the dial is above both

#### Scenario: Dialog of another program
- **WHEN** the user activates a dialog of another program
- **THEN** the settings window is behind the dialog and the window it belongs to

#### Scenario: Empty desktop
- **WHEN** the user clicks on the empty desktop
- **THEN** the settings window stays where it can be seen
