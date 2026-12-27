# asus-dial Specification

## Purpose

Keeps odial and the dial that ASUS installs on Windows from reacting to the same touches, without taking anything from the user for good.

## Requirements

### Requirement: Never both
On Windows, odial SHALL NOT use the touchpad while the service of the ASUS dial, `ASUSDialService`, is anything but stopped. It SHALL ask Windows for that immediately before it acts. It SHALL also notice within a few seconds when it is started or stopped, and SHALL pause or go on without being restarted.

#### Scenario: ASUS dial left on
- **WHEN** odial starts while the ASUS dial runs
- **THEN** odial ignores touches, does not change the light, and the log names the service that is in the way

#### Scenario: Switched on again by an update
- **WHEN** an update by ASUS starts its dial while odial's dial is on
- **THEN** odial's dial leaves the screen, and from then on odial ignores touches and leaves the light alone

#### Scenario: Touched before odial has noticed
- **WHEN** the service of the ASUS dial has just been started and the user turns odial's dial at once
- **THEN** odial does nothing with that touch and pauses

#### Scenario: Switched off later
- **WHEN** the user stops that service while odial waits
- **THEN** odial's dial works, and is on if the light is on

#### Scenario: No ASUS dial
- **WHEN** the software of ASUS is not installed
- **THEN** odial works

#### Scenario: Windows does not tell
- **WHEN** Windows refuses to tell odial whether this service runs
- **THEN** odial waits as if it ran, and the log says why

### Requirement: Dial of the touchpad driver
The touchpad driver of ASUS has a dial of its own, which a swipe from the corner icon switches together with the light. While that driver switches the dial, odial's dial SHALL be on exactly while the driver's is, also after a start and after a pause, and odial SHALL NOT switch the light or the dial itself. Without that driver, or with its dial switched off for good, odial SHALL switch the dial and the light as on Linux.

#### Scenario: Swipe
- **WHEN** a finger swipes from the corner icon to the centre, and later again
- **THEN** the light and odial's dial go on together, and later off together

#### Scenario: On before odial starts
- **WHEN** odial starts while the light of the dial is on
- **THEN** odial's dial is on

#### Scenario: Unlocked again
- **WHEN** the screen was locked while the dial was on, and is unlocked
- **THEN** the dial is on again without a swipe

#### Scenario: Holding the icon, or not using the dial
- **WHEN** a finger rests on the corner icon, or nobody touches the dial for the idle timeout
- **THEN** the dial stays as it is

#### Scenario: Driver of Windows
- **WHEN** the touchpad uses the driver of Windows instead of that of ASUS
- **THEN** a swipe switches odial's dial and the light, and the dial goes off after the idle timeout if one is set

### Requirement: Telling the user
While the ASUS dial keeps odial from working, the settings window SHALL say so on every page and SHALL say how to switch it off. It SHALL look again whenever the user returns to the window.

#### Scenario: Opening the settings
- **WHEN** the ASUS dial runs and the user opens the settings window
- **THEN** the window names the ASUS dial as the reason why odial does not react, and menus can still be edited

#### Scenario: Mistake in the file
- **WHEN** the ASUS dial runs and the configuration file has a mistake
- **THEN** the window shows both

#### Scenario: Switched off meanwhile
- **WHEN** the user stops the service of the ASUS dial and returns to the open window
- **THEN** the window no longer mentions it

### Requirement: Opening with the driver's dial
When the touchpad driver of ASUS switches its dial on while odial runs and does not pause, odial's dial SHALL also open. After a start, after a pause, and when a driver with its dial on has only just begun to switch odial's dial, that SHALL stay closed.

#### Scenario: Swipe
- **WHEN** a finger swipes from the corner icon to the centre
- **THEN** the light goes on, and odial's dial appears on the screen

#### Scenario: Started later
- **WHEN** odial starts while the light of the dial is on
- **THEN** odial's dial is on, but not on the screen

#### Scenario: Update of the driver
- **WHEN** odial's dial is off, and the driver of ASUS comes back with its dial on
- **THEN** odial's dial is on, but not on the screen

#### Scenario: After a pause
- **WHEN** the screen was locked while the dial was on, and is unlocked
- **THEN** the dial is on again, but not on the screen

### Requirement: Switching the ASUS dial off
If the ASUS dial can start or runs, the installer SHALL offer to end it and to keep its service `ASUSDialService` from starting, and SHALL do so only if the user agrees. It SHALL NOT delete or change files of ASUS, and SHALL NOT touch other services or the touchpad driver of ASUS.

#### Scenario: Agreed
- **WHEN** the user leaves the offer selected and installs odial
- **THEN** the ASUS dial is off, also after a restart, the touchpad moves the pointer as before, and the swipe from the corner icon switches odial's dial

#### Scenario: Declined
- **WHEN** the user deselects the offer
- **THEN** the service of ASUS is as it was, and odial waits

#### Scenario: Unattended installation
- **WHEN** the installer runs without a window and nobody asked for the offer
- **THEN** the service of ASUS is as it was

#### Scenario: Nothing to switch off
- **WHEN** the ASUS dial is not installed, or its service is already switched off
- **THEN** the installer does not show the offer

#### Scenario: A service does not stop
- **WHEN** the user agreed and the service of the ASUS dial does not end
- **THEN** odial is installed, the installer says that the ASUS dial is off after the next restart, and the service does not start again

### Requirement: Bringing the ASUS dial back
Uninstalling odial SHALL give the service, if its installer switched it off and it is still switched off, the start type it had before, and SHALL start it if it ran. If that fails, the uninstaller SHALL say how to do it by hand.

#### Scenario: Uninstalled
- **WHEN** odial switched the ASUS dial off, was updated twice, and is then uninstalled
- **THEN** the ASUS dial works as before the first installation

#### Scenario: Never switched off
- **WHEN** the user declined the offer and switched the service off without odial
- **THEN** uninstalling odial does not switch it on

#### Scenario: Changed meanwhile
- **WHEN** odial switched the ASUS dial off, and an update of ASUS or the user has given its service another start type since
- **THEN** uninstalling odial leaves the service as it is

#### Scenario: Removed meanwhile
- **WHEN** odial switched the ASUS dial off, the user removed the software of ASUS, and then uninstalls odial
- **THEN** odial is removed without an error, and nothing of ASUS is created
