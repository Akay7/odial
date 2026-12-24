## ADDED Requirements

### Requirement: Reloading the services
The services of odial and its display SHALL support reloading, so that a user can apply an edited configuration file without restarting them.

#### Scenario: Edited by hand
- **WHEN** both services run and the user edits the file and runs `systemctl --user reload odial odial-display`
- **THEN** both use the new configuration, and neither has been restarted
