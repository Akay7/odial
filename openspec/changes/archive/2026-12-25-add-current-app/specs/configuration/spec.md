## MODIFIED Requirements

### Requirement: Application profiles
The system SHALL use the first application entry that matches the active window, and the default profile when none matches. Matching SHALL ignore case and look for the configured text inside the window class or executable path, or inside the window title for title patterns. Text for the class or executable that ends with a digit SHALL only match where no other digit follows.

#### Scenario: Match by executable
- **WHEN** an entry matches "code" and the active executable is `/usr/share/code/code`
- **THEN** that entry's functions are used

#### Scenario: Title does not match a class pattern
- **WHEN** an entry matches "firefox" and only the window title contains "firefox"
- **THEN** the entry is not used

#### Scenario: No match
- **WHEN** no entry matches the active window
- **THEN** the default profile is used

#### Scenario: Longer number
- **WHEN** an entry matches "steam_app_123" and the class of the active window is `steam_app_1234`
- **THEN** the entry is not used

#### Scenario: Newer version
- **WHEN** an entry matches "blender-5" and the class of the active window is `blender-5.1`
- **THEN** that entry's functions are used

## ADDED Requirements

### Requirement: Name of an application
An `[[app]]` entry SHALL be able to have a `name` for people. It SHALL NOT change which windows the entry is for. An empty name SHALL be refused.

#### Scenario: Named game
- **WHEN** an entry matches "steam_app_123" and has the name "Blue Estate"
- **THEN** it is used for windows of the class `steam_app_123`, and not for others with "Blue Estate" in their title
