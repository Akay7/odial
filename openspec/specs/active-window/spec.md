# active-window Specification

## Purpose

Tells the dial which application the user is working in, so that its functions fit.

## Requirements

### Requirement: Following the active window
The system SHALL learn the class, title and executable of KWin's active window when it starts, when another window becomes active and when the title changes.

#### Scenario: Another window
- **WHEN** KWin reports another active window
- **THEN** its class, title and the executable of its process are available

#### Scenario: No window
- **WHEN** no window is active, or its process cannot be read
- **THEN** the missing parts are empty and the default functions apply

### Requirement: KWin script
The system SHALL replace a script left over from an earlier run, SHALL load it again when KWin restarts, and SHALL remove it when it stops.

#### Scenario: Left over from a crash
- **WHEN** an earlier script is still loaded at start
- **THEN** it is unloaded before the new one is loaded and started

#### Scenario: KWin not ready
- **WHEN** KWin refuses the script or does not answer
- **THEN** the dial uses the default functions, and loading is tried again until it works
