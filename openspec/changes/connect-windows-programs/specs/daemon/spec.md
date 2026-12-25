# Spec Delta

## ADDED Requirements

### Requirement: Commands to a running odial
On Windows, `odial --reload` SHALL make a running odial and its display read the configuration again, and `odial --stop` SHALL end both cleanly and return when they have ended. Reloading SHALL follow the same rules as on Linux. Both SHALL only reach programs of the same user in the same session.

#### Scenario: Edited by hand
- **WHEN** the user edits the file and runs `odial --reload`
- **THEN** both use the new configuration, and the dial stays on

#### Scenario: Mistake in the file
- **WHEN** the file has a mistake and the user runs `odial --reload`
- **THEN** odial goes on with the old configuration, and the log names the file and the problem

#### Scenario: Not running
- **WHEN** neither odial, its display nor `odial --session` runs
- **THEN** both commands say so and end with status 1

#### Scenario: Stopped to replace the programs
- **WHEN** `odial --stop` has ended with status 0
- **THEN** no program that `odial --session` runs is left or started again, so that the files can be replaced

### Requirement: Stopping on Windows
On Windows, the system SHALL also release the pointer and switch the dial off when the user signs out, the computer shuts down, or the terminal that odial runs in is closed.

#### Scenario: Signing out
- **WHEN** the user signs out while the dial is on
- **THEN** the light on the touchpad is off afterwards

#### Scenario: Another program keeps the user signed in
- **WHEN** the user begins to sign out, but another program prevents it
- **THEN** odial goes on

### Requirement: Log on Windows
On Windows, the programs SHALL write their log to files in the user's local application data, together at most 4 MB. The log SHALL NOT contain touches unless the user asks for them.

#### Scenario: Problem
- **WHEN** the configuration has a mistake at sign-in
- **THEN** the log has the time, the file and the problem

#### Scenario: Months of use
- **WHEN** the programs have logged far more than 4 MB
- **THEN** the log files together are not larger than 4 MB, and have the latest messages

#### Scenario: Turning the dial
- **WHEN** the user turns the dial and has not asked for touches in the log
- **THEN** the log has no positions of the finger

### Requirement: Running both programs on Windows
On Windows, `odial --session` SHALL run odial and its display for the current user. It SHALL start each of them again after a failure, but not after one that only the user can fix, and SHALL end them when it is stopped. Applications that the dial started SHALL go on.

#### Scenario: Touchpad lost
- **WHEN** odial ends because it lost a device
- **THEN** it is started again after a short delay, and the display keeps running

#### Scenario: Configuration error
- **WHEN** odial ends with status 2
- **THEN** it is not started again until `odial --session` is run anew

#### Scenario: Fails again and again
- **WHEN** a program fails 20 times within two minutes
- **THEN** it is not started again, and the log says so

#### Scenario: Run twice
- **WHEN** `odial --session` already runs for the user and is run again
- **THEN** programs that had ended for good are started, and none runs twice

#### Scenario: Application from the dial
- **WHEN** the dial has started an application and `odial --session` is stopped
- **THEN** the application goes on
