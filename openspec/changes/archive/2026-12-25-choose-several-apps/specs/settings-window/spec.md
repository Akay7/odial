## MODIFIED Requirements

### Requirement: Applications
The window SHALL list the applications that have their own menu, after an entry for all other applications. It SHALL let the user add several from the installed programs, with a search, and remove one. An application SHALL be shown with its name, or with its pattern if no installed program fits.

#### Scenario: Add
- **WHEN** the user adds a program that has no layout
- **THEN** it appears in the list without functions, and the search stays open

#### Scenario: Already there
- **WHEN** an application in the search already has a menu
- **THEN** it is marked as added and cannot be added again

#### Scenario: Remove
- **WHEN** the user removes an application
- **THEN** the normal menu applies to it after saving

## ADDED Requirements

### Requirement: Searching for applications
The search SHALL keep its text, its scroll position and its choice of programs as long as the window is open, also while the user is on another page. The field for the text SHALL stay visible while the list is scrolled. The user SHALL be able to limit the list to the programs that have a layout. A list that changes because of another text or choice SHALL start at its top.

#### Scenario: Back in the search
- **WHEN** the user searches, scrolls, adds an app, opens it and chooses to add another app
- **THEN** the search has the same text and the same position as before

#### Scenario: Only ready-made menus
- **WHEN** the user limits the list to apps with a ready-made menu
- **THEN** Firefox is in it, and a program without a layout is not
