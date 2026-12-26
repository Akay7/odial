# Spec Delta

## ADDED Requirements

### Requirement: Shortcuts while a key is held
The held key SHALL reach the active application together with the action, as with a real wheel or key. If the shortcut has the held key itself, it SHALL arrive as one shortcut, and the key SHALL still count as held afterwards.

#### Scenario: Scrolling with Ctrl
- **WHEN** a function with the key Ctrl scrolls, and the user holds Ctrl and turns
- **THEN** the application gets the scrolling with Ctrl, which zooms in most of them

#### Scenario: Shortcut with the held key
- **WHEN** a function with the key Ctrl sends Ctrl and Z, and the user holds the left Ctrl key and turns three steps
- **THEN** the application gets Ctrl and Z three times, and Ctrl is still held after each

#### Scenario: Key of the other side
- **WHEN** the same function runs while the user holds the right Ctrl key
- **THEN** the application gets Ctrl and Z three times as well
