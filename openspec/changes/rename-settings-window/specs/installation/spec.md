# Spec Delta

## MODIFIED Requirements

### Requirement: Settings program
The settings window SHALL be installed without extra rights and SHALL appear among the desktop's programs. It SHALL be called "odial settings" there, in its title bar and wherever the system shows a name for the program. odial SHALL work without it.

#### Scenario: Opening
- **WHEN** a user searches for "odial" in the program menu, or on Linux for "dial"
- **THEN** the settings window is found and opens for that user's own configuration

#### Scenario: Another dial on the computer
- **WHEN** the program menu also has an app of the manufacturer for its own dial
- **THEN** the name of the settings window shows that it belongs to odial
