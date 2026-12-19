# Spec Delta

## ADDED Requirements

### Requirement: Memory
On a system with fontconfig, the display SHALL use less than 10 MB of memory that it does not share with other programs, however many fonts are installed.

#### Scenario: Many fonts
- **WHEN** thousands of fonts are installed and the dial has been shown
- **THEN** the display uses less than 10 MB

#### Scenario: Other scripts
- **WHEN** a title contains characters that the usual font does not have
- **THEN** they are shown in another installed font that has them
