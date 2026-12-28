# Spec Delta

## ADDED Requirements

### Requirement: New window in front on Windows
On Windows, once a new settings window has been in front, it SHALL NOT raise itself any more. What the user chooses after that stays in front, also while the settings are still opening.

#### Scenario: Another window chosen meanwhile
- **WHEN** the settings open in front, and the user clicks on another window before the settings have finished opening
- **THEN** that window is in front, and stays there
