# Spec Delta

## ADDED Requirements

### Requirement: Asked to close by another program
On Windows, the settings window SHALL react to another program that asks all of its windows to close, such as the installer, as to a click on its cross. If it stays open after that, it SHALL go on showing the results of what the user does, and SHALL close with its cross. This SHALL also apply while the window is opening.

#### Scenario: Nothing to save
- **WHEN** the installer asks the window to close and there are no unsaved changes
- **THEN** the window closes by itself

#### Scenario: Kept open
- **WHEN** the window asks about unsaved changes because of the installer, and the user cancels both
- **THEN** a switch in the window still moves when the user clicks on it, and the window closes with its cross

#### Scenario: Still opening
- **WHEN** the installer asks the window to close before it is there
- **THEN** the window opens, and closes when it is asked again
