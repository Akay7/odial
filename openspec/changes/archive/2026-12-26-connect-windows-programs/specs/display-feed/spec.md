# Spec Delta

## ADDED Requirements

### Requirement: Own programs only on Windows
On Windows, the programs of odial SHALL only talk to those of the same user in the same session, and not to those of this user that Windows trusts less than usual programs. Before one of them sends anything to another, it SHALL check that the other one belongs to its own user.

#### Scenario: Another account
- **WHEN** another account offers a display under the same name
- **THEN** odial does not send anything to it

#### Scenario: Part of a browser
- **WHEN** a program that runs with low integrity tries to connect, even only to read
- **THEN** Windows refuses it

#### Scenario: Two accounts signed in
- **WHEN** two accounts are signed in and both run odial
- **THEN** each odial reaches its own display and settings window

## MODIFIED Requirements

### Requirement: Messages
The system SHALL describe the complete picture in each JSON message to the display, on Linux as a datagram to `odial-display.sock` in the user's runtime directory: whether the dial is on, and the menu, the open function or the pressed centre. A selection SHALL be sent as its number. A message SHALL NOT be longer than 16 KiB.

#### Scenario: Menu
- **WHEN** the dial shows a menu of 3 functions on 4 slices with the second selected
- **THEN** the message has 4 titles and 4 icons, the last ones empty, and the second as the selection

#### Scenario: Centre released
- **WHEN** the centre is released
- **THEN** the menu or function shown before the press is sent again

#### Scenario: Large menu
- **WHEN** a menu has too many or too long titles for one message
- **THEN** icons are left out and titles are shortened, and the display still shows the right selection, even if titles have become equal

#### Scenario: Two accounts
- **WHEN** two accounts are logged in and each has a display
- **THEN** each odial reaches the display of its own account

#### Scenario: Group
- **WHEN** the dial shows a group of 2 functions on 4 slices
- **THEN** the message has the titles and icons of these functions, the last two empty, like a menu
