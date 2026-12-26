## MODIFIED Requirements

### Requirement: Unusable configuration when reloading
If the configuration cannot be used when reloading, the system SHALL keep using the old one completely and SHALL log the file and the problem.

#### Scenario: Mistake in the file
- **WHEN** the file has a setting with an impossible value and odial is reloaded
- **THEN** the dial works as before, and the log names the file and the setting

#### Scenario: Layout missing
- **WHEN** the touchpad is unknown and the new configuration has no layout
- **THEN** the dial works as before, and the log names the touchpad's id and the `[layout]` setting

## ADDED Requirements

### Requirement: Reporting skipped settings
When the system starts, is reloaded or checks the configuration, it SHALL name everything in the file that it skips, with the line.

#### Scenario: File of a later version
- **WHEN** odial is reloaded with a file that has a new key for a function and a setting of a later version
- **THEN** the new key is sent, and the log names the unknown setting and its line

#### Scenario: Checking
- **WHEN** the user checks a file with a misspelled setting with `--check`
- **THEN** the program names the setting and its line, and ends with status 0
