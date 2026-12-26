# Spec Delta

## ADDED Requirements

### Requirement: Windows colours style
On Windows, the style `windows` SHALL use the light or dark mode for apps, the accent colour in the shade that Windows gives its own controls in that mode, and the font of Windows, with the flat surfaces, thin lines and soft shadow of Windows 11. A change of these in the settings of Windows, or a contrast theme there, SHALL apply to a running display. The style SHALL NOT use logos or copied graphics of Microsoft.

#### Scenario: Dark mode
- **WHEN** Windows is in dark mode for apps and the dial opens
- **THEN** the dial is dark, and the selected part has the accent colour in the lighter shade that Windows uses there

#### Scenario: Changed while running
- **WHEN** the user chooses another accent colour in Windows
- **THEN** the dial has it the next time it appears, without restarting anything

#### Scenario: Light accent colour
- **WHEN** the accent colour is very light or very dark
- **THEN** texts on it still have a contrast of at least 4.5 to 1

#### Scenario: Contrast theme
- **WHEN** a contrast theme of Windows is on
- **THEN** background, text and selected part have the colours that the theme has for them

### Requirement: Sharp picture on Windows
On Windows, the dial SHALL be drawn for the scale of its screen, also if that is not a whole number.

#### Scenario: Two screens
- **WHEN** the built-in screen has 150 %, another one has 100 %, and the dial appears in the normal size on each of them
- **THEN** its picture is 354 pixels wide on the first and 236 on the second, and Windows does not stretch it

### Requirement: Screen of the dial on Windows
On Windows, the dial SHALL appear on the screen of the active window, or else on the main screen, in the area that the taskbar leaves free. It SHALL NOT appear in the taskbar or among the windows of Alt + Tab.

#### Scenario: Second screen
- **WHEN** the active window is on the second screen and the dial opens
- **THEN** the dial is on the second screen

#### Scenario: Only the desktop
- **WHEN** no window is active, or only the desktop, and the dial opens
- **THEN** the dial is on the main screen

#### Scenario: Switching windows
- **WHEN** the dial is on the screen and the user presses Alt + Tab
- **THEN** the dial is not in the list

## MODIFIED Requirements

### Requirement: KDE colours style
On Linux, the style `kde` SHALL use the colours of the user's KDE colour scheme as they are when the display starts or is reloaded, and the light Breeze colours if they cannot be read.

#### Scenario: Dark scheme
- **WHEN** the user has chosen a dark colour scheme in KDE
- **THEN** the dial has the dark background, the text and the selection colour of that scheme
