# dial-light Specification

## Purpose

Shows on the touchpad itself whether the dial is on.

## Requirements

### Requirement: Switching the light
Unless the touchpad driver of ASUS switches the dial, as `asus-dial` describes, the system SHALL light the dial when it switches on and darken it when it switches off, using the touchpad's feature report 13.

#### Scenario: On
- **WHEN** the light is switched on
- **THEN** the touchpad receives the unlock command and then the activate command

#### Scenario: Off
- **WHEN** the light is switched off
- **THEN** the touchpad receives the lock command and then the deactivate command

#### Scenario: Not possible
- **WHEN** the device does not accept the command
- **THEN** an error is returned, so the dial can go on working without a light
