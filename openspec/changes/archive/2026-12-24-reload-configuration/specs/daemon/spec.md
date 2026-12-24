## ADDED Requirements

### Requirement: Reloading the configuration
On the user signal 1 (`SIGUSR1`) the system SHALL read its configuration again, from the same place as at the start, and use all of it without ending or switching the dial off. Functions SHALL change in the same way as when another window becomes active.

#### Scenario: Changed menu
- **WHEN** the dial is on, a function is added to the menu of the active window and odial is reloaded
- **THEN** the dial stays on and its menu has the new function

#### Scenario: Unchanged menu
- **WHEN** a finger turns the open function, and odial is reloaded with a change to the menu of another application only
- **THEN** the turn goes on

#### Scenario: Changed settings
- **WHEN** `hide_after`, `menu_slices` or another setting is changed and odial is reloaded
- **THEN** the dial uses the new value

#### Scenario: New key
- **WHEN** the new configuration uses a key that the old one did not, and odial is reloaded
- **THEN** the dial can send that key

#### Scenario: Reloaded during the start
- **WHEN** the configuration is changed and odial is reloaded while it is still starting
- **THEN** all of the new configuration is used, as with a later reload

#### Scenario: File removed
- **WHEN** the user's configuration file has been removed and odial is reloaded
- **THEN** the defaults are used

### Requirement: Unusable configuration when reloading
If the configuration cannot be used when reloading, the system SHALL keep using the old one completely and SHALL log the file and the problem.

#### Scenario: Mistake in the file
- **WHEN** the file has a misspelled setting and odial is reloaded
- **THEN** the dial works as before, and the log names the file and the setting

#### Scenario: Layout missing
- **WHEN** the touchpad is unknown and the new configuration has no layout
- **THEN** the dial works as before, and the log names the touchpad's id and the `[layout]` setting

### Requirement: Reloading keeps the limits
Reloading SHALL NOT give the system any access that it gave up at the start, SHALL NOT let a configured layout replace the built-in one of a known touchpad in an installed odial, and SHALL NOT create an input device while another user is at the screen.

#### Scenario: Another user at the screen
- **WHEN** odial is reloaded with a new key while another user is at the screen
- **THEN** no input device appears until the first user is back, and the key works then

#### Scenario: Large layout
- **WHEN** an installed odial knows the touchpad and is reloaded with a layout as large as the touchpad
- **THEN** the dial keeps its real size
