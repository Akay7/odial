# Spec Delta

## ADDED Requirements

### Requirement: Native look on Windows
On Windows, the window SHALL look like the settings of Windows 11: its light or dark mode, accent colour, font, rounded controls and a title bar in the same mode. A change of the mode or the accent colour in Windows SHALL apply to an open window. There SHALL be no choice of a look for the window.

#### Scenario: Dark mode
- **WHEN** Windows is in dark mode for apps and the window opens
- **THEN** its title bar, backgrounds, texts and lists are dark, and the main button has the accent colour

#### Scenario: Changed while open
- **WHEN** the user changes Windows to light mode while the window is open
- **THEN** the window becomes light, and everything entered in it stays

#### Scenario: Unusual accent colour
- **WHEN** the accent colour is very light or very dark
- **THEN** the text on the main button still has a contrast of at least 4.5 to 1

#### Scenario: Contrast theme
- **WHEN** a contrast theme of Windows is on
- **THEN** texts, backgrounds, borders and the chosen entry have the colours of that theme

#### Scenario: Contrast theme while the dial is off
- **WHEN** a contrast theme is on and the dial on the screen is switched off
- **THEN** the page for the dial still shows which style and size are chosen

### Requirement: Words of Windows
On Windows, the window SHALL call things as Windows does: "Win" for the Windows key, and "Don't save" for discarding changes.

#### Scenario: Shortcut with the Windows key
- **WHEN** a function sends `KEY_LEFTMETA` and `KEY_TAB`
- **THEN** the window shows "Win + Tab"

#### Scenario: Closing with changes
- **WHEN** the user closes the window with changes that are not saved
- **THEN** the choices are "Save", "Don't save" and "Cancel"

### Requirement: Style of the desktop
The page for the dial SHALL offer only the style with the colours of the desktop that it runs on: "KDE colours" on Linux and "Windows colours" on Windows. The other styles SHALL be offered on both.

#### Scenario: On Windows
- **WHEN** the user opens the page for the dial on Windows without having chosen a style
- **THEN** "Windows colours" is selected, beside Classic, Dusk, Light and Minimal

#### Scenario: File from Linux
- **WHEN** the file has `style = "kde"` and the window opens on Windows
- **THEN** "Windows colours" is selected, and the file is not changed by that

### Requirement: Programs on Windows
On Windows, the window SHALL offer the programs of the Start menu, also those from the Microsoft Store, with the names they have there. It SHALL leave out uninstallers, documents and links to websites. A menu SHALL apply to the windows of its program, also if the Start menu only starts a helper that opens the program, and SHALL NOT apply to a program that only has the same text in its name or its folder.

#### Scenario: Adding Firefox
- **WHEN** Firefox is installed and the user adds it
- **THEN** the window offers "Firefox" once, adds its ready-made menu, and the menu applies when Firefox is active

#### Scenario: Started by a helper
- **WHEN** the entry for Blender in the Start menu starts `blender-launcher.exe`, and the user adds Blender
- **THEN** the menu applies to the window of `blender.exe`

#### Scenario: Name inside of another one
- **WHEN** the user adds a program whose file is `steam.exe`, and works in a program in the folder `C:\Steam\steamapps\common`
- **THEN** the menu does not apply there

#### Scenario: Website behind another program
- **WHEN** an entry of the Start menu opens a website with `explorer.exe`
- **THEN** the window does not offer it

### Requirement: Ready-made functions on Windows
On Windows, the ready-made functions and menus SHALL use the shortcuts that are the default there: "Undo and redo" redoes with Ctrl + Y, and the menu of a program sends what that program has on Windows.

#### Scenario: Undo and redo
- **WHEN** the user adds "Undo and redo" from the list on Windows
- **THEN** turning right sends Ctrl and Y, and turning left sends Ctrl and Z

#### Scenario: Program with another shortcut
- **WHEN** the user adds Krita on Windows, which redoes with Ctrl + Shift + Z there too
- **THEN** its menu sends Ctrl, Shift and Z

#### Scenario: Known programs
- **WHEN** a program with a ready-made menu is installed on Windows
- **THEN** its ready-made menu is offered as on Linux, with the shortcuts that it has on Windows

### Requirement: Shortcuts that Windows keeps
Windows carries out many shortcuts with the Windows key itself, so the window does not see all of their keys. On Windows, the window SHALL NOT record a part of such a shortcut as if it were the whole one. It SHALL say that the shortcut has to be written into the file. The same applies to PrtScn, of which the window only sees the release.

#### Scenario: Win + Tab
- **WHEN** the user records a shortcut and presses the Windows key and Tab, and Windows shows all windows
- **THEN** the function has the shortcut it had before, and the window says what to do

#### Scenario: PrtScn
- **WHEN** the user records a shortcut and presses PrtScn, and the window gets its release
- **THEN** the function has the shortcut it had before, and the window says what to do

### Requirement: Saved changes on Windows
On Windows, saving SHALL make a running odial and its display use the new configuration without restarting them. If odial does not run, saving SHALL start it.

#### Scenario: odial runs
- **WHEN** the dial is on and the user saves a changed menu
- **THEN** the dial is still on and has the new menu

#### Scenario: odial does not run
- **WHEN** odial does not run and the user saves
- **THEN** the file is saved, and odial and its display run with it

#### Scenario: odial cannot start
- **WHEN** odial does not start within a few seconds
- **THEN** the window says that the changes are saved but not used yet, and names the folder with the log

### Requirement: One window on Windows
On Windows, opening the settings from the Start menu while the window is open SHALL bring that window to the front instead of opening another one. A window that was opened for another file does not count.

#### Scenario: Opened twice
- **WHEN** the window is minimised with changes that are not saved, and the user opens it from the Start menu
- **THEN** the same window is in front, with these changes

#### Scenario: Window for another file
- **WHEN** a window that was started with `--config` is in front of the usual one, and the user opens the settings from the Start menu
- **THEN** the usual window is in front

### Requirement: Whole window on the screen
On Windows, the window SHALL open inside of the part of the screen that the taskbar leaves free. If it has no room there, it SHALL be made smaller.

#### Scenario: Large scale
- **WHEN** the window opens on a screen with 2880 x 1800 pixels at 250 %
- **THEN** all of it can be seen, with the button "Save", and nothing of it is behind the taskbar

## MODIFIED Requirements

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
- **WHEN** saving succeeds on Linux and odial runs as a service
- **THEN** odial uses the new menus without the user doing anything else; if it does not run as a service, the window says so

### Requirement: Appearance
On KDE Plasma the window SHALL use the colours of the user's colour scheme. On other desktops of Linux, or if they cannot be read, it SHALL use KDE's Breeze colours, light or dark as the desktop asks for.

#### Scenario: Own colour scheme
- **WHEN** the user has chosen a colour scheme in KDE and opens the window
- **THEN** its backgrounds, texts, buttons and the selection have the colours of that scheme

#### Scenario: Another desktop
- **WHEN** the window opens on GNOME in dark mode
- **THEN** it uses the dark Breeze colours
