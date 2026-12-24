# settings-window Specification

## Purpose

Lets users set up the dial menu of each application without editing a file.

## Requirements

### Requirement: Applications
The window SHALL list the applications that have their own menu, after an entry for all other applications. It SHALL let the user add one from the installed programs, with a search, and remove one. An application SHALL be shown with its name, or with its pattern if no installed program fits.

#### Scenario: Add
- **WHEN** the user adds a program that has no layout
- **THEN** it appears in the list without functions, and the functions added next belong to it

#### Scenario: Already there
- **WHEN** the user adds an application that already has a menu
- **THEN** the existing entry is chosen, which is the one that odial would use, and its functions stay as they are

#### Scenario: Remove
- **WHEN** the user removes an application
- **THEN** the normal menu applies to it after saving

### Requirement: Functions
The window SHALL show the functions of the chosen application in their order, and SHALL let the user add, change, move and delete them. A function SHALL be either turned, with an action for each direction, or pressed, with one action. An action SHALL be a shortcut, a command or scrolling.

#### Scenario: Ready-made function
- **WHEN** the user adds "Zoom" from the list
- **THEN** turning right sends Ctrl and = and turning left sends Ctrl and -

#### Scenario: Own shortcut
- **WHEN** the user records a shortcut and presses Ctrl, Shift and Z
- **THEN** the action sends exactly these keys

#### Scenario: Normal menu
- **WHEN** the file has no functions for all other applications
- **THEN** the window shows the built-in ones

### Requirement: Saving
No change to a menu SHALL be written before the user saves. Saving SHALL change only what the user changed: other sections and settings that the window does not show SHALL stay, and so SHALL comments, except those of something that the user deletes and those inside a list that is written in one piece, such as `app = [{ ... }]`. The window SHALL NOT write a configuration that odial refuses, and SHALL show the reason instead.

#### Scenario: First use
- **WHEN** there is no file and the user adds a menu for one application and saves
- **THEN** the new file contains that application, and the built-in normal menu still applies

#### Scenario: Hidden settings
- **WHEN** the user changes the title of a function that has a `threshold` and a `value`
- **THEN** both are still there after saving

#### Scenario: Application without functions
- **WHEN** an application has no functions and the user saves
- **THEN** nothing is written, and the window names the application

#### Scenario: File with a mistake
- **WHEN** the existing file cannot be read by odial
- **THEN** the window shows the mistake and does not overwrite the file

#### Scenario: File changed meanwhile
- **WHEN** another program has changed the file since the window was opened
- **THEN** saving does not overwrite it, and the window says why

#### Scenario: Closing
- **WHEN** the user closes the window with changes that are not saved, or while something has been entered in a function
- **THEN** the window asks first

#### Scenario: Use at once
- **WHEN** saving succeeds and odial runs as a service
- **THEN** odial uses the new menus without the user doing anything else; if it does not run as a service, the window says so

### Requirement: Appearance
On KDE Plasma the window SHALL use the colours of the user's colour scheme. Elsewhere, or if they cannot be read, it SHALL use KDE's Breeze colours, light or dark as the desktop asks for.

#### Scenario: Own colour scheme
- **WHEN** the user has chosen a colour scheme in KDE and opens the window
- **THEN** its backgrounds, texts, buttons and the selection have the colours of that scheme

#### Scenario: Another desktop
- **WHEN** the window opens on GNOME in dark mode
- **THEN** it uses the dark Breeze colours

### Requirement: Layouts
An added program that has a layout SHALL start with the functions of that layout, which the user can change like any others. There SHALL be layouts for Firefox, Chrome and Chromium, Thunderbird, LibreOffice Writer, Calc and Impress, Shotcut, Kdenlive, Blender, GIMP, Krita, Inkscape, FreeCAD, Audacity, MuseScore, VLC, mpv, Okular, and Visual Studio Code with its open-source builds. A layout SHALL only use shortcuts that the program has by default, and SHALL NOT use a letter or digit alone.

#### Scenario: Known program
- **WHEN** the user adds Firefox
- **THEN** its menu has Scroll, Switch tab, Zoom and Volume, and nothing is written before saving

#### Scenario: Programs of one suite
- **WHEN** the user adds LibreOffice Writer and LibreOffice Calc
- **THEN** each gets its own layout

#### Scenario: Other packages of a program
- **WHEN** the user adds a known program that was installed from Flathub
- **THEN** it gets the same layout

### Requirement: Installed programs
A program that is installed more than once SHALL be offered once, and a menu added for it SHALL apply to all its versions. Installed programs count as one if they have the same name, or if they share a window class and their names begin with the same word.

#### Scenario: Several versions
- **WHEN** Blender 5.1 and Blender 5.2 are installed and their windows have the same class
- **THEN** the window offers one entry named Blender

#### Scenario: New version
- **WHEN** the user has added Blender and a newer version replaces the installed one
- **THEN** the menu applies to it too, and the window still shows the name Blender

#### Scenario: Two packages
- **WHEN** Firefox is installed from the distribution and from Flathub under the same name
- **THEN** the window offers Firefox once, and a menu added for it applies to both

#### Scenario: Different programs
- **WHEN** two programs with different names share a window class
- **THEN** the window offers both

### Requirement: Groups
The window SHALL let the user add a group with a name to a menu, open it, rename it, move it and delete it with its functions. An open group SHALL offer the same for its functions as a menu, except for adding groups, and a way back to the menu. A new group SHALL have an icon.

#### Scenario: New group
- **WHEN** the user adds the group "Programs" and adds a function in it
- **THEN** after saving, the dial's menu has the entry Programs with that function in it

#### Scenario: Empty group
- **WHEN** a group has no functions and the user saves
- **THEN** nothing is written, and the window names the group and its application

#### Scenario: Groups in the file
- **WHEN** the user moves or renames a group that was written by hand
- **THEN** its functions, with their comments and hidden settings, stay in it

#### Scenario: Name being entered
- **WHEN** the user has typed a name for a group and closes the window or chooses another application
- **THEN** it is not lost without asking, as with a function

### Requirement: Saving keeps the dial on
Saving SHALL make a running odial and its display use the new configuration without restarting them. If a service cannot be reloaded, it SHALL be restarted instead.

#### Scenario: Trying a change
- **WHEN** the dial is on and the user saves a changed menu in the settings window
- **THEN** the dial is still on and has the new menu

#### Scenario: Service of an older version
- **WHEN** the service file is from a version without reloading
- **THEN** saving restarts the service, and the new menu is used

### Requirement: Dial on the screen
The window SHALL have a page on which the user switches the dial on the screen on or off, and chooses after how many whole seconds without a touch it leaves the screen, or that it stays. The page SHALL have a tab of its own beside the one for the apps, and the list of apps SHALL only be shown with the menus of the apps. The page SHALL show what the file says, or else the defaults.

#### Scenario: Apart from the apps
- **WHEN** the user opens the page for the dial on the screen
- **THEN** the list of apps is not there, and "Apps" leads back to the menu that was open before

#### Scenario: Other time
- **WHEN** the user enters 10 seconds
- **THEN** the file has `hide_after = 10`, the rest of it is unchanged, and an unused dial leaves the screen after 10 seconds

#### Scenario: Stay
- **WHEN** the user switches the time off
- **THEN** the file has `hide_after = 0`, and the dial stays until it is closed or switched off

#### Scenario: Time switched on again
- **WHEN** the time was off and the user switches it on
- **THEN** 5 seconds are suggested

#### Scenario: No number
- **WHEN** the user has left the field empty or entered something that is not a whole number above 0
- **THEN** the file keeps the last valid time, and the window says what to enter

#### Scenario: Picture off
- **WHEN** the user switches the dial on the screen off
- **THEN** the time cannot be changed, but keeps its value

### Requirement: Saving the dial on the screen at once
Every change on this page SHALL be saved and used at once, without a button, and SHALL follow the same rules for the file as saving a menu. Changes to menus that are not saved yet SHALL NOT be saved with it, and SHALL stay in the window.

#### Scenario: Menus that are not saved
- **WHEN** the user has changed a menu without saving it, and then switches the dial on the screen off
- **THEN** the file has `show = false` and the old menu, and the new menu can still be saved

#### Scenario: Not possible
- **WHEN** the file cannot be written, or another program has changed it in the meantime
- **THEN** the window says why, and the page shows what applied before

### Requirement: Choosing a style and a size
The page for the dial on the screen SHALL let the user choose one of the styles by its name and, separately, one of the sizes. It SHALL show those that are set.

#### Scenario: Choose
- **WHEN** the user chooses Dusk while the dial is on the screen
- **THEN** the file has `style = "dusk"`, the rest of it is unchanged, and the dial has the new look without being touched

#### Scenario: Picture off
- **WHEN** the dial on the screen is switched off
- **THEN** the style and the size cannot be changed, but keep their values

#### Scenario: Small dial in any style
- **WHEN** the user chooses Dusk and then Compact
- **THEN** the dial is small and still looks like Dusk
