# Spec Delta

## ADDED Requirements

### Requirement: Active window on Windows
On Windows, the system SHALL learn the class, title and executable of the active window when it starts, when another window becomes active and when the title changes. The class SHALL be the name of the program file without `.exe`, followed by a space and the application id that Windows has for the window, if any. The desktop, the taskbar and other surfaces of Windows itself SHALL count as no window.

#### Scenario: Same configuration as on Linux
- **WHEN** a configuration from Linux has `match = ["firefox"]` and Firefox becomes active on Windows
- **THEN** the dial has the menu for Firefox

#### Scenario: App from the Microsoft Store
- **WHEN** an app from the Store becomes active
- **THEN** the class and the executable are those of the app, and not those of the frame that Windows puts around it

#### Scenario: Desktop or taskbar
- **WHEN** the configuration has a menu for the File Explorer, `match = ["explorer"]`, and the user clicks on the desktop or the taskbar
- **THEN** the dial has the menu for all other applications, and the one for the File Explorer only in its windows

#### Scenario: Program cannot be read
- **WHEN** Windows does not tell the executable of the active window
- **THEN** the missing parts are empty, and a menu can still be chosen by the title or the application id

## MODIFIED Requirements

### Requirement: Following the active window
On KDE Plasma, the system SHALL learn the class, title and executable of KWin's active window when it starts, when another window becomes active and when the title changes.

#### Scenario: Another window
- **WHEN** KWin reports another active window
- **THEN** its class, title and the executable of its process are available

#### Scenario: No window
- **WHEN** no window is active, or its process cannot be read
- **THEN** the missing parts are empty and the default functions apply

### Requirement: KWin script
On KDE Plasma, the system SHALL replace a script left over from an earlier run, SHALL load it again when KWin restarts, and SHALL remove it when it stops.

#### Scenario: Left over from a crash
- **WHEN** an earlier script is still loaded at start
- **THEN** it is unloaded before the new one is loaded and started

#### Scenario: KWin not ready
- **WHEN** KWin refuses the script or does not answer
- **THEN** the dial uses the default functions, and loading is tried again until it works
