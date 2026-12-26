# Spec Delta

## ADDED Requirements

### Requirement: Programs of the administrator
Windows keeps ordinary programs from controlling programs that run as administrator. The documentation SHALL say that the dial does not work in them, and odial SHALL NOT ask for administrator rights to avoid that.

#### Scenario: Back to an ordinary program
- **WHEN** a program that runs as administrator was active and the user returns to an ordinary one
- **THEN** the dial works again, without a pressed key or a held pointer left over
