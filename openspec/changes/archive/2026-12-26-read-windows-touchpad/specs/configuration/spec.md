# Spec Delta

## MODIFIED Requirements

### Requirement: Values of the built-in functions
The built-in Volume and Brightness functions SHALL show their current value in percent, using only what a KDE Plasma system, or Windows with odial, already has.

#### Scenario: Volume
- **WHEN** the built-in Volume function is open and the default output is at 45 %
- **THEN** its value is 45 with the unit %

#### Scenario: Brightness
- **WHEN** the built-in Brightness function is open and the backlight is at 300000 of 400000
- **THEN** its value is 75 with the unit %

#### Scenario: On Windows
- **WHEN** one of them is open on Windows
- **THEN** its value is the number that Windows itself shows for the volume or the brightness

#### Scenario: No backlight
- **WHEN** the computer has no backlight, or its brightness or maximum cannot be read
- **THEN** the function works without a value
