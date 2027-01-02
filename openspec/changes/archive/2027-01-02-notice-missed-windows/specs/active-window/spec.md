## ADDED Requirements

### Requirement: Active window at a touch on Windows
Windows does not tell of every window that becomes active. So on Windows, the system SHALL also find out which window is active when a finger lands on the touchpad, before the touch has any effect. It SHALL NOT wait for that longer than a moment.

#### Scenario: Windows does not tell
- **WHEN** a folder comes to the front, Windows does not tell that, and the user turns the dial
- **THEN** the dial has the menu for the File Explorer from the start of the touch

#### Scenario: Windows is slow
- **WHEN** a finger lands on the dial and finding out the window takes long
- **THEN** the touch begins after a moment all the same. If another menu is only found after that, the rest of this touch does nothing, and the next one has the right menu
