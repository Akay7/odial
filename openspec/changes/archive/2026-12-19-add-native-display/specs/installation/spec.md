# Spec Delta

## ADDED Requirements

### Requirement: Display service
The display SHALL be installed as a program without extra rights, with a service for all accounts that starts with the graphical session and starts it again after a failure. The dial SHALL work without it.

#### Scenario: Login
- **WHEN** an account logs in to Plasma
- **THEN** its display runs, and appears when the dial is switched on
