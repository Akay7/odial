# Spec Delta

## MODIFIED Requirements

### Requirement: Hidden settings
On KDE Plasma and on Windows the system SHALL know whether the settings are hidden, which means that there is a settings window and every one is minimised. It SHALL learn this when it starts and whenever it changes. Without a report they SHALL count as not hidden.

#### Scenario: Minimised and shown again
- **WHEN** the user minimises the only settings window and later clicks on it in the task bar
- **THEN** the settings are hidden, and then not any more

#### Scenario: Closed while minimised
- **WHEN** a minimised settings window ends and a new one opens
- **THEN** the settings are not hidden

#### Scenario: Two windows
- **WHEN** one of two settings windows is minimised and the other one closes
- **THEN** the settings are not hidden before, and are hidden afterwards

#### Scenario: Started later
- **WHEN** odial starts while the settings window is minimised
- **THEN** the settings are hidden
