## ADDED Requirements

### Requirement: Preview from the settings window
The system SHALL accept menus from the settings window that are not in the configuration file, and SHALL use them, including their keys, until the window has saved them, closes or crashes. It SHALL then use the file again. Everything but the menus SHALL stay as in the file.

#### Scenario: Trying a change
- **WHEN** the user has changed a function to another key without saving, and turns the dial
- **THEN** the new key is sent

#### Scenario: Window crashes
- **WHEN** the settings window ends without closing the preview
- **THEN** the dial has the menus of the file again

#### Scenario: Preview that cannot be used
- **WHEN** a preview has a mistake
- **THEN** it is refused, and the dial keeps what it had

#### Scenario: Another user at the screen
- **WHEN** a preview arrives while another user is at the screen
- **THEN** no device is created or used
