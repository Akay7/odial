# Spec Delta

## ADDED Requirements

### Requirement: Start at sign-in in the settings window
On Windows, the settings window SHALL have a switch for the start of odial at sign-in, which makes the same choice for the user's own account as `odial --autostart on` and `off`, and asks for no administrator. The switch SHALL only be there if Windows starts odial at sign-in at all.

#### Scenario: Switched off
- **WHEN** the user switches the start off in the window
- **THEN** that is saved at once, the window says that odial goes on until the user signs out, and it does not start at the next sign-in of that account

#### Scenario: Cannot be saved
- **WHEN** the choice of the user cannot be written
- **THEN** the window says why, and the switch shows what still is the case

#### Scenario: Switched with the command
- **WHEN** the user runs `odial --autostart off` while the window is open, and goes back to the window
- **THEN** the switch is off

#### Scenario: Nothing starts odial
- **WHEN** odial was built without the installer, or an administrator has switched its start off for all accounts
- **THEN** the window has no switch for it
