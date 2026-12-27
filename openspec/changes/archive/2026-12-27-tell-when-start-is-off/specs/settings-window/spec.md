# Spec Delta

## ADDED Requirements

### Requirement: Start that is switched off
On Windows, the settings window SHALL say on the pages for the menus that odial does not start at sign-in, if the user has switched that off for their account or an administrator for all accounts. A message about something that the user has just done, or about changes that are not saved, SHALL come first. If nobody has switched it off, or if no installer has set up the start, the window SHALL NOT say anything about it there.

#### Scenario: Switched off for the account
- **WHEN** the user has switched the start off and opens the window later
- **THEN** the window says at the bottom that odial does not start at sign-in, and names the page where this can be changed

#### Scenario: Something else to say
- **WHEN** the start is switched off and the user changes a menu
- **THEN** the window says what is not saved, and says it about the start again after saving and choosing another menu

#### Scenario: Built without the installer
- **WHEN** Windows does not start odial because it was never installed
- **THEN** the window says nothing about the start

### Requirement: Explaining a start that is switched off
The page for the dial on the screen SHALL say below the switch for the start what it means that it is off, also if Windows shows its own switch as on. If an administrator has switched the start off for all accounts, the page SHALL say this in place of the switch, and SHALL have a button that opens the page of Windows with this setting, which Windows calls Startup Apps.

#### Scenario: Own switch
- **WHEN** the switch is off
- **THEN** the page says that odial does not start at sign-in, even if Startup Apps shows it as on, and that it starts when the user saves a change in this window

#### Scenario: Switched off in Windows
- **WHEN** odial is switched off under Startup Apps, and the user opens the page
- **THEN** the page has no switch, says that the start is switched off for all accounts, and names Startup Apps

#### Scenario: Going there
- **WHEN** the user clicks on "Open Startup Apps", switches odial on there and comes back
- **THEN** the page has the switch of the account again, and odial starts at the next sign-in if that is on

### Requirement: Switching the start on again
Switching the start on in the settings window SHALL also start odial if it does not run. Switching it off SHALL NOT end it.

#### Scenario: odial does not run
- **WHEN** odial does not run and the user switches its start on in the window
- **THEN** the dial works without signing out
