## ADDED Requirements

### Requirement: Place of the active window
On KDE Plasma, the system SHALL know where the active window is on all screens together while the configuration has a wheel that points with the cursor. It SHALL learn when the window moves or changes its size, and when the screens change. If the place is not known, the middle of all screens SHALL count.

#### Scenario: Full screen
- **WHEN** a game changes from a window to full screen
- **THEN** the next touch points around the middle of the screen

#### Scenario: No wheel
- **WHEN** no function has a wheel that points with the cursor
- **THEN** moving a window tells odial nothing
