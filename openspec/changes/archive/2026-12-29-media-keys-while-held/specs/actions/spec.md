## MODIFIED Requirements

### Requirement: Shortcuts while a key is held
The held key SHALL reach the active application together with the action, as with a real wheel or key. If the shortcut has the held key itself, it SHALL arrive as one shortcut, and the key SHALL still count as held afterwards. Media keys on KDE Plasma are described on their own.

#### Scenario: Scrolling with Ctrl
- **WHEN** a function with the key Ctrl scrolls, and the user holds Ctrl and turns
- **THEN** the application gets the scrolling with Ctrl, which zooms in most of them

#### Scenario: Shortcut with the held key
- **WHEN** a function with the key Ctrl sends Ctrl and Z, and the user holds the left Ctrl key and turns three steps
- **THEN** the application gets Ctrl and Z three times, and Ctrl is still held after each

#### Scenario: Key of the other side
- **WHEN** the same function runs while the user holds the right Ctrl key
- **THEN** the application gets Ctrl and Z three times as well

## ADDED Requirements

### Requirement: Media keys while a key is held
On KDE Plasma, a single key for the volume, the microphone, the brightness, the keyboard light or the media player SHALL do what Plasma does for it, also while Shift, Ctrl or Alt counts as held. What Plasma does for both keys together SHALL come first. If it does nothing for either, the system SHALL press the key. A step for which Plasma has not said within half a second what it does SHALL be left out.

#### Scenario: Volume with Ctrl
- **WHEN** a function with the key Ctrl sends `KEY_VOLUMEUP`, and the user holds Ctrl and turns three steps
- **THEN** the volume rises three times by the usual step, and Plasma shows it

#### Scenario: Volume with Shift
- **WHEN** Plasma has its usual shortcuts, and the same function has the key Shift instead
- **THEN** each step changes the volume by 1 %

#### Scenario: Own shortcut
- **WHEN** the user has given Ctrl and Volume Up an action of its own in the system settings
- **THEN** holding Ctrl and turning carries out that action

#### Scenario: Not a shortcut of Plasma
- **WHEN** Plasma has no action for a media key, with or without the held key
- **THEN** the key is pressed, and the active application gets it with the held key

#### Scenario: Plasma does not answer
- **WHEN** Plasma hangs while the user turns
- **THEN** the dial goes on without a pause, and none of these steps is carried out or pressed later, also if another user has come to the screen

#### Scenario: Program that does not run
- **WHEN** a program that is closed still has a shortcut for Ctrl and Volume Up
- **THEN** the volume changes as without it
