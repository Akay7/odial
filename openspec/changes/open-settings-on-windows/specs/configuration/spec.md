# Spec Delta

## MODIFIED Requirements

### Requirement: Application profiles
The system SHALL use the first application entry that matches the active window, and the default profile when none matches. Matching SHALL ignore case and look for the configured text inside the window class or executable path, or inside the window title for title patterns. A pattern for a whole name is the exception.

#### Scenario: Match by executable
- **WHEN** an entry matches "code" and the active executable is `/usr/share/code/code`
- **THEN** that entry's functions are used

#### Scenario: Title does not match a class pattern
- **WHEN** an entry matches "firefox" and only the window title contains "firefox"
- **THEN** the entry is not used

#### Scenario: No match
- **WHEN** no entry matches the active window
- **THEN** the default profile is used

## ADDED Requirements

### Requirement: Whole names
A pattern for the class or executable that starts with `=` SHALL only match if the rest of it is the whole window class, the file name of the executable with or without `.exe`, or the application id that Windows has for the window. The folders of the executable SHALL NOT count. An `=` without a name SHALL be rejected.

#### Scenario: Whole name
- **WHEN** an entry matches "=Code" and the active executable is `C:\Programs\code.exe`
- **THEN** that entry's functions are used

#### Scenario: Whole name in another one
- **WHEN** an entry matches "=Code" and the active executable is `C:\Code\Adobe Media Encoder.exe`
- **THEN** the entry is not used
