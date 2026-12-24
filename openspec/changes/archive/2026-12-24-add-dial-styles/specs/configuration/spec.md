## ADDED Requirements

### Requirement: Style setting
The section `[display]` SHALL accept the setting `style`, which is one of `classic`, `dusk`, `kde`, `light` and `minimal`. It SHALL be `classic` by default.

#### Scenario: Left out
- **WHEN** the configuration does not mention `style`
- **THEN** the dial looks as it did before there were styles

#### Scenario: Unknown style
- **WHEN** the style is none of these
- **THEN** the configuration is rejected with a message that names the setting

### Requirement: Size setting
The section `[display]` SHALL accept the setting `size`, which is `normal` or `compact`. It SHALL be `normal` by default, and SHALL apply to every style.

#### Scenario: Unknown size
- **WHEN** the size is neither of them
- **THEN** the configuration is rejected with a message that names the setting
