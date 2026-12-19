# Spec Delta

## ADDED Requirements

### Requirement: Settings survive a restart
Restarting the display service SHALL NOT close a settings window that the display has opened.

#### Scenario: Saving
- **WHEN** the user opens the settings with a click on the dial and saves
- **THEN** the dial uses the new menus, and the settings window stays open
