# active-window Specification

## Purpose

Tells the dial which application the user is working in, so that its functions fit.

## Requirements

### Requirement: Following the active window
On KDE Plasma, the system SHALL learn the class, title and executable of KWin's active window when it starts, when another window becomes active and when the title changes.

#### Scenario: Another window
- **WHEN** KWin reports another active window
- **THEN** its class, title and the executable of its process are available

#### Scenario: No window
- **WHEN** no window is active, or its process cannot be read
- **THEN** the missing parts are empty and the default functions apply

### Requirement: KWin script
On KDE Plasma, the system SHALL replace a script left over from an earlier run, SHALL load it again when KWin restarts, and SHALL remove it when it stops.

#### Scenario: Left over from a crash
- **WHEN** an earlier script is still loaded at start
- **THEN** it is unloaded before the new one is loaded and started

#### Scenario: KWin not ready
- **WHEN** KWin refuses the script or does not answer
- **THEN** the dial uses the default functions, and loading is tried again until it works

### Requirement: Settings window left out
The system SHALL NOT treat odial's settings window as the active window. While it is active, the class, title and executable of the window that was active before SHALL stay available. While it is active and has chosen a menu, the dial SHALL have that menu instead of the one for the window before.

#### Scenario: Settings opened from Firefox
- **WHEN** Firefox is active, has its own menu, and the user clicks on the dial to open the settings
- **THEN** the dial keeps the menu of Firefox

#### Scenario: Another app chosen in the settings
- **WHEN** the user then chooses GIMP in the settings window
- **THEN** the dial has the menu for GIMP, and stays closed if it was closed

#### Scenario: Another window
- **WHEN** GIMP is chosen in the settings window and the user changes to Firefox and back
- **THEN** the dial has the menu for Firefox while that is active, and then the one for GIMP again

#### Scenario: Nothing before
- **WHEN** odial starts while the settings window is the active one
- **THEN** the default functions apply until another window becomes active

### Requirement: Settings window above the dial
On KDE Plasma, the settings window SHALL be above the on-screen dial when it becomes the active window. A click on the dial MAY bring the dial to the front, and a click on the settings window SHALL bring that to the front again. When another window becomes active, it SHALL be an ordinary window again.

#### Scenario: Overlap
- **WHEN** the settings window opens at the place of the dial
- **THEN** all of the settings window can be seen and used, and it covers the dial there

#### Scenario: Dial dragged
- **WHEN** the settings window covers a part of the dial, and the user drags the dial and then clicks on the settings window
- **THEN** the settings window is above the dial again

#### Scenario: Back to work
- **WHEN** the settings window is open and the user activates another window
- **THEN** that window can cover the settings window, and the dial is above both

### Requirement: Window for the settings
The system SHALL tell the settings window the class, executable and title of the window that was used last, when it asks.

#### Scenario: Settings opened from a game
- **WHEN** a game is active, and the user clicks on the dial to open the settings
- **THEN** the settings window gets the class, executable and title of the game

#### Scenario: Nothing before
- **WHEN** no window has been active before the settings window
- **THEN** all three are empty

#### Scenario: Program replaced
- **WHEN** the file of the program was replaced while it runs, for example by an update
- **THEN** the executable is still the path that it was started from

### Requirement: Hidden settings
On KDE Plasma and on Windows the system SHALL know whether the settings are hidden, which means that there is a settings window and every one is minimised. It SHALL learn this when it starts and whenever it changes. Without a report they SHALL count as not hidden.

#### Scenario: Minimised and shown again
- **WHEN** the user minimises the only settings window and later clicks on it in the task bar
- **THEN** the settings are hidden, and then not any more

#### Scenario: Closed while minimised
- **WHEN** a minimised settings window ends and a new one opens
- **THEN** the settings are not hidden

#### Scenario: Two windows
- **WHEN** one of two settings windows is minimised and the other one closes
- **THEN** the settings are not hidden before, and are hidden afterwards

#### Scenario: Started later
- **WHEN** odial starts while the settings window is minimised
- **THEN** the settings are hidden

### Requirement: Active window on Windows
On Windows, the system SHALL learn the class, title and executable of the active window when it starts, when another window becomes active and when the title changes. The class SHALL be the name of the program file without `.exe`, followed by a space and the application id that Windows has for the window, if any. The desktop, the taskbar and other surfaces of Windows itself SHALL count as no window.

#### Scenario: Same configuration as on Linux
- **WHEN** a configuration from Linux has `match = ["firefox"]` and Firefox becomes active on Windows
- **THEN** the dial has the menu for Firefox

#### Scenario: App from the Microsoft Store
- **WHEN** an app from the Store becomes active
- **THEN** the class and the executable are those of the app, and not those of the frame that Windows puts around it

#### Scenario: Desktop or taskbar
- **WHEN** the configuration has a menu for the File Explorer, `match = ["explorer"]`, and the user clicks on the desktop or the taskbar
- **THEN** the dial has the menu for all other applications, and the one for the File Explorer only in its windows

#### Scenario: Program cannot be read
- **WHEN** Windows does not tell the executable of the active window
- **THEN** the missing parts are empty, and a menu can still be chosen by the title or the application id

### Requirement: Settings window above the dial on Windows
On Windows, the settings window SHALL be above the on-screen dial while it is the active window, and an ordinary window when another one becomes active.

#### Scenario: Overlap
- **WHEN** the settings window opens at the place of the dial
- **THEN** all of the settings window can be seen and used

#### Scenario: Dial appears later
- **WHEN** the settings window is the active one and the dial appears at the same place
- **THEN** the dial is below the settings window, and above all other windows

#### Scenario: Back to work
- **WHEN** the user activates another window
- **THEN** that window covers the settings window where they overlap, and the dial is above both

#### Scenario: Dialog of another program
- **WHEN** the user activates a dialog of another program
- **THEN** the settings window is behind the dialog and the window it belongs to

#### Scenario: Empty desktop
- **WHEN** the user clicks on the empty desktop
- **THEN** the settings window stays where it can be seen

### Requirement: Place of the active window
On KDE Plasma and on Windows, while a wheel points with the cursor, the system SHALL use the place that the active window has at that moment, without its frame on Windows, on all screens together. This also holds after the window has moved or changed its size, and after the screens have changed. If the place is not known, the middle of all screens SHALL count on KDE Plasma, and the middle of the main screen on Windows.

#### Scenario: Full screen
- **WHEN** a game changes from a window to full screen
- **THEN** the next touch points around the middle of the screen

#### Scenario: No wheel
- **WHEN** no function has a wheel that points with the cursor
- **THEN** moving a window tells odial nothing

### Requirement: Active window at a touch on Windows
Windows does not tell of every window that becomes active. So on Windows, the system SHALL also find out which window is active when a finger lands on the touchpad, before the touch has any effect. It SHALL NOT wait for that longer than a moment.

#### Scenario: Windows does not tell
- **WHEN** a folder comes to the front, Windows does not tell that, and the user turns the dial
- **THEN** the dial has the menu for the File Explorer from the start of the touch

#### Scenario: Windows is slow
- **WHEN** a finger lands on the dial and finding out the window takes long
- **THEN** the touch begins after a moment all the same. If another menu is only found after that, the rest of this touch does nothing, and the next one has the right menu
