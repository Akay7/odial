# Spec Delta

## ADDED Requirements

### Requirement: Commands to a running odial
On Windows, `odial --reload` SHALL make a running odial and its display read the configuration again, and `odial --stop` SHALL end both cleanly and return when they have ended. If one of them does not end in time, `odial --stop` SHALL still end the others, name it and end with status 1. Reloading SHALL follow the same rules as on Linux. Both SHALL only reach programs of the same user in the same session.

#### Scenario: Edited by hand
- **WHEN** the user edits the file and runs `odial --reload`
- **THEN** both use the new configuration, and the dial stays on

#### Scenario: Mistake in the file
- **WHEN** the file has a mistake and the user runs `odial --reload`
- **THEN** odial goes on with the old configuration, and the log names the file and the problem

#### Scenario: Reloading during the start
- **WHEN** the user edits the file and runs `odial --reload` while odial starts
- **THEN** odial uses the new configuration, whether the command has reached it or not

#### Scenario: One program hangs
- **WHEN** a program does not react and the user runs `odial --stop`
- **THEN** the other programs end, and the command names the one that is left

#### Scenario: Not running
- **WHEN** neither odial, its display nor `odial --session` runs
- **THEN** both commands say so and end with status 1

#### Scenario: Stopped to replace the programs
- **WHEN** `odial --stop` has ended with status 0
- **THEN** no program that `odial --session` runs is left or started again, so that the files can be replaced

### Requirement: Stopping on Windows
On Windows, the system SHALL also release the pointer and switch the dial off when the user signs out, the computer shuts down, or the terminal that odial runs in is closed.

#### Scenario: Signing out
- **WHEN** the user signs out while a finger is on the dial
- **THEN** the pointer is free, the dial is off, and so is its light, unless the touchpad driver of ASUS switches that, as `asus-dial` describes

#### Scenario: Another program keeps the user signed in
- **WHEN** the user begins to sign out, but another program prevents it
- **THEN** odial goes on

### Requirement: Log on Windows
On Windows, the programs SHALL write their log to files in the user's local application data, together at most 4 MB. The log SHALL NOT contain touches unless the user asks for them. The programs SHALL NOT wait for the log or for what they print, except for a moment at their end. If lines are left out because of that, the log SHALL say how many.

#### Scenario: Problem
- **WHEN** the configuration has a mistake at sign-in
- **THEN** the log has the time, the file and the problem

#### Scenario: Nobody takes what is printed
- **WHEN** odial runs in a terminal that takes nothing at the moment, for example because text is selected
- **THEN** the dial goes on and the pointer is released as always, and the log file has every line

#### Scenario: Months of use
- **WHEN** the programs have logged far more than 4 MB
- **THEN** the log files together are not larger than 4 MB, and have the latest messages

#### Scenario: Turning the dial
- **WHEN** the user turns the dial and has not asked for touches in the log
- **THEN** the log has no positions of the finger

### Requirement: Running both programs on Windows
On Windows, `odial --session` SHALL run odial and its display for the current user. It SHALL start each of them again after a failure, but not after one that only the user can fix, and SHALL end them when it is stopped. Applications that the dial started SHALL go on, and so SHALL an odial or a display that it has not started.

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

#### Scenario: Run again while it ends
- **WHEN** `odial --session` is run while an earlier one still ends its programs
- **THEN** it waits for that, and then runs both programs

#### Scenario: Application from the dial
- **WHEN** the dial has started an application and `odial --session` is stopped
- **THEN** the application goes on
