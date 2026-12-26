# Spec Delta

## REMOVED Requirements

### Requirement: Swipe setting
**Reason**: The swipe is the only gesture that switches the dial, so it cannot be switched off.
**Migration**: None needed. The setting is still accepted.

## ADDED Requirements

### Requirement: Settings without effect
The configuration SHALL accept the settings `activation_time` and `swipe` of earlier versions with any value. They SHALL have no effect. `swipe = false` SHALL be reported with its line, because the user had switched the swipe off. The others SHALL NOT be reported, because every copy of the earlier defaults has them.

#### Scenario: File of an earlier version
- **WHEN** a file has `activation_time = 1.0` and `swipe = false`
- **THEN** it is accepted, the swipe switches the dial, and the second setting and its line are reported

#### Scenario: Copy of the earlier defaults
- **WHEN** a file has `activation_time = 1.0` and `swipe = true`
- **THEN** it is accepted, and nothing is reported

## MODIFIED Requirements

### Requirement: Files of earlier versions
The system SHALL accept every file that a released version accepts, and report nothing in it but `swipe = false`. Its settings SHALL keep their meaning, except for those in "Settings without effect", and except that text for a class or executable that ends with a digit no longer matches a longer number, see "Application profiles".

#### Scenario: After an update
- **WHEN** the user updates odial and has a file with every setting of an earlier release
- **THEN** the file is used, and nothing in it is reported but `swipe = false`

### Requirement: Built-in defaults
The system SHALL work without a configuration file. Any omitted setting SHALL take its documented default, and an omitted default profile SHALL provide scroll, volume and brightness functions.

#### Scenario: Empty configuration
- **WHEN** the configuration is empty
- **THEN** the dial does not switch off because it is idle, the rotation threshold is 90 degrees and the menu has at least 4 slices
- **AND** the default profile offers Scroll, Volume and Brightness
