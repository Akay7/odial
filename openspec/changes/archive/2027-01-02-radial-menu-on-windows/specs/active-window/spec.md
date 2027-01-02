# active-window Specification Delta

## MODIFIED Requirements

### Requirement: Place of the active window
On KDE Plasma and on Windows, while a wheel points with the cursor, the system SHALL use the place that the active window has at that moment, without its frame on Windows, on all screens together. This also holds after the window has moved or changed its size, and after the screens have changed. If the place is not known, the middle of all screens SHALL count on KDE Plasma, and the middle of the main screen on Windows.

#### Scenario: Full screen
- **WHEN** a game changes from a window to full screen
- **THEN** the next touch points around the middle of the screen

#### Scenario: No wheel
- **WHEN** no function has a wheel that points with the cursor
- **THEN** moving a window tells odial nothing
