## ADDED Requirements

### Requirement: Functions without the dial on the screen
A function SHALL accept `show`, by default true. A group SHALL NOT.

#### Scenario: Only one function
- **WHEN** an app has two functions, and one of them has `show = false`
- **THEN** the configuration is accepted, and only that function keeps the dial off the screen

#### Scenario: Group
- **WHEN** a group has `show = false`
- **THEN** the configuration is refused, and the message says what a group can have
