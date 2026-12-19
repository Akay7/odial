# Spec Delta

## MODIFIED Requirements

### Requirement: Touchpad layout
The system SHALL provide a layout for known touchpads by vendor and product id. A configured layout SHALL replace it, unless the caller asks for the known layout first.

#### Scenario: Known touchpad
- **WHEN** the touchpad is 2808:0357 and no layout is configured
- **THEN** the ProArt layout is used

#### Scenario: Configured layout
- **WHEN** the configuration contains a layout
- **THEN** it is used for any touchpad

#### Scenario: Known layout first
- **WHEN** the configuration contains a layout and the caller asks for the known layout first
- **THEN** the configured layout is used only for an unknown touchpad

#### Scenario: Unknown touchpad
- **WHEN** the touchpad is unknown and no layout is configured
- **THEN** no layout is returned, so the caller can explain what to configure
