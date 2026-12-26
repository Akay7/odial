# Spec Delta

## REMOVED Requirements

### Requirement: Swipe setting
**Reason**: The swipe is the only gesture that switches the dial, so it cannot be switched off.
**Migration**: None needed. The setting is still accepted.

## ADDED Requirements

### Requirement: Settings without effect
The configuration SHALL accept the settings `activation_time` and `swipe` of earlier versions with any value. They SHALL have no effect.

#### Scenario: File of an earlier version
- **WHEN** a file has `activation_time = 1.0` and `swipe = false`
- **THEN** it is accepted, and the swipe switches the dial

## MODIFIED Requirements

### Requirement: Built-in defaults
The system SHALL work without a configuration file. Any omitted setting SHALL take its documented default, and an omitted default profile SHALL provide scroll, volume and brightness functions.

#### Scenario: Empty configuration
- **WHEN** the configuration is empty
- **THEN** the dial does not switch off because it is idle, the rotation threshold is 90 degrees and the menu has at least 4 slices
- **AND** the default profile offers Scroll, Volume and Brightness
