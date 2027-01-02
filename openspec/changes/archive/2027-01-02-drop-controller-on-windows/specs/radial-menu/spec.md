# radial-menu Specification Delta

## MODIFIED Requirements

### Requirement: Pointing with a stick
On KDE Plasma, with `right-stick` or `left-stick`, the system SHALL push that stick of a virtual gamepad all the way in the direction of the finger. It SHALL let it go back to the middle only after the button is released, so that the game still knows the direction then.

#### Scenario: Left bumper
- **WHEN** the wheel has the button `BTN_TL`, and the finger moves to the right side and lifts
- **THEN** the left bumper is pressed, the right stick is pushed to the right, the bumper is released, and then the stick is in the middle again

#### Scenario: Left trigger
- **WHEN** the wheel has the button `BTN_TL2`
- **THEN** the left trigger is pulled all the way while the finger is on the ring

#### Scenario: Next touch at once
- **WHEN** the finger touches the ring again right after the lift
- **THEN** the stick is in the middle before the button is pressed again

### Requirement: Letting go in every case
The system SHALL release the button and the stick also when a second finger touches, the dial is switched off, another program comes to the front, the functions or the virtual devices change, another user comes to the screen, or odial ends. The rest of that touch SHALL do nothing.

#### Scenario: Another window
- **WHEN** the wheel is open and the window of another program becomes active, also if that has the same functions
- **THEN** the button is released, and moving the finger on does nothing

#### Scenario: Reload without the gamepad
- **WHEN** the left bumper holds the wheel open, and a new configuration has no wheel for a gamepad
- **THEN** the button is released before the gamepad goes, and odial runs on

#### Scenario: Stopped
- **WHEN** odial is stopped while the wheel is open
- **THEN** the button does not stay down, unless Windows refuses the release at that moment, and the stick does not stay pushed

#### Scenario: Killed
- **WHEN** odial is killed on KDE Plasma while the wheel is open
- **THEN** its button and the stick are released at once

### Requirement: Certain release on Windows
On Windows, if it is not certain that a key or a mouse button of a wheel was released, because a prompt or a program with more rights is in front, the system SHALL release it as soon as Windows takes that. If odial has ended before, it SHALL release the buttons of all wheels in its configuration file that work on Windows and are down when it starts again and its user is at the screen. Until then, pressing the button itself also ends it.

#### Scenario: Prompt for an administrator
- **WHEN** Windows asks for an administrator while the wheel is open, the finger lifts, and the user then answers the prompt
- **THEN** the button is up when the window before is active again

#### Scenario: Program of Windows
- **WHEN** the finger lifts while a program is in front about which Windows tells nothing, and the user then goes back to the game
- **THEN** the button is up, and if it was up already, the game gets nothing

#### Scenario: Killed on Windows
- **WHEN** odial is killed while the wheel is open, and is started again after that
- **THEN** the button is released

#### Scenario: Nothing held
- **WHEN** odial starts and no button of a wheel is down
- **THEN** it sends nothing

#### Scenario: Key of a wheel that does nothing
- **WHEN** a wheel has Tab and `aim = "right-stick"`, and the user holds Tab while odial starts
- **THEN** odial does not release it, because it never holds that one

## ADDED Requirements

### Requirement: Gamepad only on KDE Plasma
On KDE Plasma, the system SHALL have a virtual gamepad as long as the configuration in use has a wheel with a button or a stick of a gamepad, and the user is at the screen. Otherwise there SHALL be none. It SHALL stay when another window becomes active. On Windows, there SHALL never be one, and odial SHALL NOT use a driver of somebody else for it.

#### Scenario: Game starts later
- **WHEN** odial runs with such a configuration and the game starts
- **THEN** the game finds the gamepad

#### Scenario: Only keys and the cursor
- **WHEN** all wheels have keys or mouse buttons and point with the cursor or the mouse
- **THEN** there is no gamepad

### Requirement: What works on Windows
On Windows, a wheel SHALL work with every key that Windows can hold and with the five buttons of a mouse, and point with the cursor or the mouse. One with a button or a stick of a controller, or with a key that Windows cannot hold, such as one for the brightness, SHALL do nothing. The log SHALL name each such function and its app once with the reason, and the rest of the configuration SHALL work.

#### Scenario: Same file
- **WHEN** a configuration has one wheel with Tab and one with the left bumper
- **THEN** odial starts, the one with Tab works, and the log names the other one and says that odial has no controller on Windows

#### Scenario: Key with a stick
- **WHEN** the wheel has the button Q and `aim = "left-stick"`, and the finger touches the ring
- **THEN** Q is not pressed

## REMOVED Requirements

### Requirement: Virtual gamepad
**Reason**: On Windows, this needs the driver ViGEmBus, which nobody maintains any more and which odial shall not depend on.
**Migration**: "Gamepad only on KDE Plasma" says what stays. On Windows, a key or a button of the mouse with the cursor or the mouse takes its place.

### Requirement: Wheel on Windows
**Reason**: It says what works with the driver, which is not used any more.
**Migration**: "What works on Windows" takes its place.
