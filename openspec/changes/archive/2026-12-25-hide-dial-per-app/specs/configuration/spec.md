## ADDED Requirements

### Requirement: Showing the dial for an application
An `[[app]]` entry SHALL be able to have `show`, which is `true` unless it is set. With `false`, the picture of the dial SHALL NOT appear for this application. The dial on the touchpad, its light and the functions SHALL work as without it.

#### Scenario: Without the setting
- **WHEN** an `[[app]]` entry has no `show`
- **THEN** the dial appears for this application

#### Scenario: Not for the normal menu
- **WHEN** the `[default]` section has `show`
- **THEN** the configuration is refused, because `show` in `[display]` is for all applications
