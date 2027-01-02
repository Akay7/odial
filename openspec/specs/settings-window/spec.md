# settings-window Specification

## Purpose

Lets users set up the dial menu of each application without editing a file.

## Requirements

### Requirement: Applications
The window SHALL list the applications that have their own menu, after an entry for all other applications. It SHALL let the user add several from the installed programs, with a search, and remove one. An application SHALL be shown with its name, or with its pattern if no installed program fits.

#### Scenario: Add
- **WHEN** the user adds a program that has no layout
- **THEN** it appears in the list without functions, and the search stays open

#### Scenario: Already there
- **WHEN** an application in the search already has a menu
- **THEN** it is marked as added and cannot be added again

#### Scenario: Remove
- **WHEN** the user removes an application
- **THEN** the normal menu applies to it after saving

### Requirement: Functions
Unless the chosen application uses the dial of Windows, the window SHALL show its functions in their order, and SHALL let the user add, change, move and delete them. A function SHALL be either turned, with an action for each direction, or pressed, with one action. An action SHALL be a shortcut, a command or scrolling.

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
- **WHEN** an application has no functions, does not use the dial of Windows, and the user saves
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

### Requirement: Layouts
An added program that has a layout SHALL start with the functions of that layout, which the user can change like any others. A layout SHALL only use shortcuts that the program has by default, and SHALL NOT use a letter or digit alone.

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

### Requirement: Opening on the current app
The window SHALL open on the menu that the dial has for the window that was used last. It SHALL open on the menu for all other applications if that window has no menu of its own or is not known.

#### Scenario: From Firefox
- **WHEN** Firefox has a menu of its own and the user opens the settings while working in it
- **THEN** the window shows the menu for Firefox

#### Scenario: No menu of its own
- **WHEN** the user opens the settings from an app without a menu of its own
- **THEN** the window shows the menu for all other apps

#### Scenario: odial does not run
- **WHEN** odial does not run or does not answer within half a second
- **THEN** the window opens on the menu for all other apps

### Requirement: Preview on the dial
The window SHALL give odial the chosen menu and all changes to menus at once, before they are saved. Groups without functions SHALL be left out of that, and so SHALL applications without any that do not use the dial of Windows, and a state that odial would still refuse SHALL NOT replace the one before. Nothing of this SHALL be written to the file before the user saves.

#### Scenario: Function moved
- **WHEN** the dial is on the screen and the user moves a function up without saving
- **THEN** the dial shows the new order, and the file has the old one

#### Scenario: New group
- **WHEN** the user adds a group that has no functions yet
- **THEN** the dial keeps the menu without it, and shows the group after its first function is added

#### Scenario: odial restarted
- **WHEN** odial restarts while the window has changes that are not saved
- **THEN** the dial has them again without another change

#### Scenario: Closing without saving
- **WHEN** the user closes the window without saving
- **THEN** the dial has the menus of the file again

### Requirement: Menu after a click on the dial
When a click on the dial brings the open window to the front, the window SHALL change to the menu that it would open on now. If it already has that menu, it SHALL stay as it is, for example with an open group. Asking whether to add an app is described on its own. Changes that are not saved SHALL stay in it.

#### Scenario: Another app
- **WHEN** the window shows the menu for Firefox, and the user changes to GIMP, which has a menu of its own, and clicks on the dial
- **THEN** the window is in front and shows the menu for GIMP

#### Scenario: Without a click on the dial
- **WHEN** the user changes to GIMP and back to the window, for example with the task bar
- **THEN** the window still shows the menu for Firefox

### Requirement: Clicks on the dial that leave the menu alone
A click while the window is the active one already SHALL NOT change its menu, and neither SHALL one on a desktop where it cannot be brought to the front. While the form for a function or for the name of a group or an app is open, or a wrong time is entered, the window SHALL stay where it is and say what to finish first.

#### Scenario: Window already in front
- **WHEN** the user has chosen another menu in the window, which is the active one, and clicks on the dial
- **THEN** the window keeps that menu

#### Scenario: Function being entered
- **WHEN** the user is entering a function for Firefox, changes to GIMP and clicks on the dial
- **THEN** the window still shows what was entered

#### Scenario: Name for another app
- **WHEN** the user is entering the name of a group, changes to a game without a menu and clicks on the dial
- **THEN** the form stays, the window says to finish it first, and does not ask about the game

### Requirement: Showing what is not saved
The window SHALL mark every menu in the list that differs from the file, and the tab for the apps while there is one. In an open menu it SHALL mark the functions that are new or changed. The functions of a group SHALL be compared with those of the group with the same title in the file, or at the same place if the group has got another title. Marks SHALL go when the changes are saved or undone.

#### Scenario: Changed function
- **WHEN** the user changes a function in the menu for Firefox
- **THEN** Firefox and this function are marked, and "Not saved: Firefox" is beside the button

#### Scenario: Function moved or deleted
- **WHEN** the user only moves or deletes a function
- **THEN** the menu is marked, but none of its functions

#### Scenario: Same function in a group
- **WHEN** the user adds "Volume" to a group, and the menu itself has "Volume" already
- **THEN** the one in the group is marked

#### Scenario: Page for the dial
- **WHEN** a menu is not saved and the user is on the page for the dial on the screen
- **THEN** the mark at the tab for the apps can be seen there

#### Scenario: Saved
- **WHEN** the user saves
- **THEN** no marks are left

### Requirement: Naming what is not saved
Beside the button for saving, the window SHALL name the changed menus and the apps that were removed, unless there is something else to say. If there are more than three, it SHALL name three and say how many more there are.

#### Scenario: App removed
- **WHEN** the user removes Firefox
- **THEN** the window names Firefox as removed and not saved

#### Scenario: Many apps
- **WHEN** the menus of five apps are not saved
- **THEN** three of them are named, followed by "and 2 more"

### Requirement: Searching for applications
The search SHALL keep its text, its scroll position and its choice of programs as long as the window is open, also while the user is on another page. The field for the text SHALL stay visible while the list is scrolled. The user SHALL be able to limit the list to the programs that have a layout. A list that changes because of another text or choice SHALL start at its top.

#### Scenario: Back in the search
- **WHEN** the user searches, scrolls, adds an app, opens it and chooses to add another app
- **THEN** the search has the same text and the same position as before

#### Scenario: Only ready-made menus
- **WHEN** the user limits the list to apps with a ready-made menu
- **THEN** Firefox is in it, and a program without a layout is not

### Requirement: Asking before closing
When the user closes the window with changes that are not saved, or while something has been entered in a form, the window SHALL ask in a dialog above its page whether to save the changes, discard them or cancel. Nothing else in the window SHALL react until the user has chosen. Enter SHALL save, and Escape SHALL cancel.

#### Scenario: Save
- **WHEN** the user chooses to save
- **THEN** the changes are saved, with those in an open form, odial uses them if it runs as a service, and the window closes

#### Scenario: Cannot be saved
- **WHEN** the user chooses to save, and something is missing in the form, or odial would refuse the configuration
- **THEN** the window stays open, with everything that was entered, and says why

#### Scenario: Discard
- **WHEN** the user chooses to discard the changes
- **THEN** the window closes, and the file stays as it was

#### Scenario: Cancel
- **WHEN** the user cancels
- **THEN** everything that was entered is still there, and a shortcut that was being recorded can be recorded again

### Requirement: Colour of buttons
The text of a button SHALL have the colour of the desktop for buttons, also if the button takes something away, as in the programs of KDE.

#### Scenario: Remove an app
- **WHEN** a menu of an app is open
- **THEN** "Remove app" looks like the other buttons

### Requirement: Switching the picture off for an app
The menu of an application that does not use the dial of Windows SHALL have a switch for whether the dial appears on the screen for it. It SHALL be saved like the other changes to a menu, and mark the menu as not saved until then. While the picture is switched off for all applications, the switch SHALL NOT be usable.

#### Scenario: Game
- **WHEN** the user switches the picture off in the menu of a game and saves
- **THEN** its entry in the file has `show = false`, and nothing else has changed

#### Scenario: On again
- **WHEN** the user switches it on again
- **THEN** the menu has no changes that are not saved, if there are no others

### Requirement: Click on the dial that leads to an offer
After such a click, the search for applications and the page for the dial on the screen SHALL give way to the menu for all other applications if the window asks whether to add the app. An application that was added and has no functions yet SHALL count as one with a menu.

#### Scenario: From the search
- **WHEN** the search is open, and the user starts a game without a menu and clicks on the dial
- **THEN** the window shows the menu for all other apps, and the question above it

#### Scenario: From a group
- **WHEN** a group in the menu for all other apps is open, and the user clicks on the dial in a game without a menu and chooses not to add it
- **THEN** the group is still open

#### Scenario: No functions yet
- **WHEN** the user has added a game, goes back to it before adding a function, and clicks on the dial
- **THEN** the window shows the menu for the game, which is still empty, without a question

### Requirement: Adding the current app
If the app that was used last has no menu of its own, the window SHALL ask in a dialog above its page whether to add one, when it opens and after each click on the dial that brings it to the front. Changes that are not saved SHALL count. Nothing else in the window SHALL react until the user has chosen. Enter SHALL add the app, and Escape SHALL not. The window SHALL NOT ask about the desktop, the taskbar or the Start menu, or if neither the class nor the executable is known.

#### Scenario: Game
- **WHEN** the user plays a game that has no menu and opens the settings with a click on the dial
- **THEN** the window asks whether to add the game

#### Scenario: Another app
- **WHEN** the question is open, and the user changes to another app without a menu and clicks on the dial
- **THEN** the question is about that app

#### Scenario: Added
- **WHEN** the user adds the app
- **THEN** the window shows its menu

#### Scenario: Not now
- **WHEN** the user chooses not to add the app
- **THEN** nothing has changed, the window shows the menu for all other apps, and asks again after the next click on the dial in that app

#### Scenario: Removed again
- **WHEN** the user removes the app without saving, and clicks on the dial in it
- **THEN** the window asks again

#### Scenario: Closing
- **WHEN** the user closes the window while it asks, and there are no unsaved changes
- **THEN** the window closes, and nothing has been added

#### Scenario: Unsaved changes
- **WHEN** the user closes the window while it asks, and there are unsaved changes
- **THEN** the question about these comes first, and after saving, the window closes without asking again

#### Scenario: Desktop
- **WHEN** the user clicks on the dial while the desktop is the active window
- **THEN** the window does not ask

#### Scenario: odial does not run
- **WHEN** odial does not run or is too old to tell the app
- **THEN** the window does not ask, and works as before

### Requirement: What is added for the current app
An installed program SHALL be added as from the search, with its ready-made menu if it has one, and the question SHALL show its name. For any other app the question SHALL have a field for the name, with the suggested name in it until the user changes it, and the window SHALL save the class of the app with that name. Without a class, it SHALL save the path of the executable. On Windows it SHALL instead save the whole name of the program, marked with `=`.

#### Scenario: Installed program
- **WHEN** the question is about Firefox, which is installed, and the user adds it
- **THEN** Firefox gets the same entry and ready-made menu as from the search

#### Scenario: Website as a program
- **WHEN** Edge has installed a website as a program on Windows, and the question is about its window
- **THEN** the question names the website, and Edge itself gets no menu

#### Scenario: Windows game
- **WHEN** the question on Linux is about a window with the class `steam_app_123` and the title "Blue Estate", and the user adds it with that name
- **THEN** the file gets, after saving, an entry that matches "steam_app_123" and has the name "Blue Estate"

#### Scenario: Game on Windows
- **WHEN** the question is about a window of `C:\Games\Blue\BEGame.exe` on Windows, which is not in the Start menu, and the user adds it with the name "Blue Estate"
- **THEN** the file gets, after saving, an entry that matches "=BEGame" and has the name "Blue Estate"

#### Scenario: Cancelled
- **WHEN** the user changes the name and then chooses not to add the app
- **THEN** nothing has changed

#### Scenario: No name
- **WHEN** the field for the name is empty
- **THEN** the app cannot be added

### Requirement: Names from the file
An application with a `name` in the file SHALL be shown with it.

#### Scenario: Named game
- **WHEN** the file has an entry with the name "Blue Estate"
- **THEN** the list and the heading of its menu show "Blue Estate" and not its pattern

### Requirement: Settings of later versions
The window SHALL open a file with settings that it does not know, show which ones odial skips, and keep them when it saves. What was skipped in the file SHALL NOT keep the user from saving something else.

#### Scenario: Going back to an earlier version
- **WHEN** the file has settings of a later version and the user opens the window
- **THEN** the menus can be changed as usual, and the window names the unknown settings with their lines

#### Scenario: Saving
- **WHEN** the user changes a function in such a file and saves
- **THEN** the file differs only in that function

#### Scenario: Application without functions
- **WHEN** the file has an application that a later version uses without functions, and the user chooses the one after it
- **THEN** the dial shows the functions of the chosen one

#### Scenario: Same title
- **WHEN** the user adds a function with the title of one that odial skips
- **THEN** nothing is written and the window says why, because a later version would refuse the file

#### Scenario: Unknown style
- **WHEN** the file has a style of a later version and the user changes only the size of the dial
- **THEN** the style in the file stays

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
On Windows, the window SHALL offer the programs of the Start menu, also those from the Microsoft Store, with the names they have there, except for a version or a kind of processor at the end. It SHALL leave out uninstallers, documents and links to websites. A menu SHALL apply to the windows of its program, also if the Start menu only starts a helper that opens the program, and SHALL NOT apply to a program that only has the same text in its name or its folder.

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

### Requirement: Programs with a layout
There SHALL be layouts for Firefox, Chrome and Chromium, Microsoft Edge, Thunderbird, LibreOffice Writer, Calc and Impress, Shotcut, Kdenlive, Blender, GIMP, Krita, Inkscape, FreeCAD, Audacity, MuseScore, VLC, mpv, Okular, and Visual Studio Code with its open-source builds.

#### Scenario: Microsoft Edge
- **WHEN** the user adds Microsoft Edge
- **THEN** its menu has Scroll, Switch tab, Zoom and Volume

#### Scenario: Website as a program
- **WHEN** the user adds a website that Microsoft Edge has installed as a program
- **THEN** it has no layout

### Requirement: Choosing the key of a function
For each function that can be turned, the window SHALL offer to use it while Shift, Ctrl or Alt is held, or with no key. The list of functions SHALL show the key. A key that another function of the same menu has, also in a group, SHALL be refused with the name of that function. On Linux, the window SHALL say which version of KDE Plasma this needs.

#### Scenario: Volume with Shift
- **WHEN** the user chooses Shift for Volume and saves
- **THEN** the file has `modifier = "shift"` for it, differs in nothing else, and the list shows Shift beside Volume

#### Scenario: No key again
- **WHEN** the user takes the key away and saves
- **THEN** the file is as it was before

#### Scenario: Key in use
- **WHEN** Volume has the key Shift, and the user chooses Shift for Zoom in the same menu
- **THEN** the window says that Volume has this key, and Zoom does not get it

#### Scenario: Trying it
- **WHEN** the user has chosen a key and not saved yet
- **THEN** the key already works on the dial, as every other change in the window

#### Scenario: Turning taken away
- **WHEN** the user changes a function with a key so that it only has a press action
- **THEN** its key goes, too

### Requirement: Explaining the keys
Below the keys of a function, the window SHALL say what holding the chosen key does, with the names of the key and the function, or, if none is chosen, what a key is for. Below a menu with functions that can be turned, but none with a key, also not in its groups, the window SHALL say that functions can have one and where it is chosen. Nothing above the tip SHALL move because of it.

#### Scenario: Chosen key
- **WHEN** the user chooses Shift for Volume
- **THEN** the window says that holding Shift and turning uses Volume, and that letting Shift go brings back what was open, and on Linux which version of KDE Plasma this needs

#### Scenario: Other title
- **WHEN** the user then changes the title to Music
- **THEN** the sentence names Music, and with an empty title it says "this function"

#### Scenario: Menu without keys
- **WHEN** the user opens a menu in which no function has a key
- **THEN** there is a tip below its buttons, and it is gone as soon as a function has a key

### Requirement: Finishing a page
The page for a function and the page for the name of a group or an app SHALL end with a button that puts what was entered into the menu, and one that drops it. The first SHALL say "Add to menu" for something new and "Keep changes" otherwise.

#### Scenario: Existing function
- **WHEN** the user opens Volume to change it
- **THEN** the page ends with "Keep changes" and "Cancel"

#### Scenario: New function
- **WHEN** the user adds an own function
- **THEN** the page ends with "Add to menu" and "Cancel"

#### Scenario: Something else is chosen first
- **WHEN** the user has changed something on the page and chooses another app
- **THEN** the page stays, and the window names the two buttons of this page

### Requirement: What a finished page changes
Below the buttons that end such a page, the window SHALL say that the dial then uses the changes as long as the window is open, and that saving makes them permanent. For a group without functions, it SHALL say instead that the dial shows the group as soon as it has a function, and that it can only be saved then. For the name of an app, it SHALL say that only the settings show it, and that saving makes it permanent.

#### Scenario: Function
- **WHEN** the user opens Volume to change it
- **THEN** the page says that the dial uses the changes while the window is open, and that Save makes them permanent

#### Scenario: New group
- **WHEN** the user adds a group
- **THEN** the page for its name says that the dial shows the group as soon as it has a function

#### Scenario: Name of an app
- **WHEN** the user renames an app
- **THEN** the page does not say that the dial uses the name

### Requirement: Choices and buttons differ
On the page for a function, what is chosen SHALL look different from the buttons that do something. The keys SHALL look like the choice between turning and pressing.

#### Scenario: Key and button
- **WHEN** Volume has the key Ctrl and its page is open
- **THEN** Ctrl has a filled circle, and only "Keep changes" is a button in the colour for the main thing to do

### Requirement: Resetting a menu
The menu for all other applications, and that of an application with a layout, SHALL have a button that brings back the functions which they have at first. It SHALL only work if the functions differ from those. Whether the dial is shown for the application, its name and what it is recognised by SHALL stay. The menu of any other application, one that is only for some windows of a program, and a group SHALL NOT have the button, and neither SHALL one that uses the dial of Windows.

#### Scenario: All other apps
- **WHEN** the user has given Volume the key Ctrl and added "Undo and redo", and resets the menu for all other apps
- **THEN** it has the built-in functions again, without a key, and "Undo and redo" is gone

#### Scenario: Known app
- **WHEN** the user has deleted Zoom from the menu for Firefox, and resets it
- **THEN** it has the functions of its layout, in their order

#### Scenario: Unknown app
- **WHEN** the user opens the menu of an app without a layout
- **THEN** there is no such button

#### Scenario: Not saved yet
- **WHEN** the user resets a menu and closes the window without saving
- **THEN** the file is as it was before

### Requirement: Comments after a reset
Resetting a menu SHALL keep the comments above its first function that have an empty line below them, and all comments at the top of the file. Those of the functions that it replaces SHALL go with them.

#### Scenario: Note at the top of the file
- **WHEN** the file begins with the comment "My dial", the functions for all other apps follow, and the user resets them
- **THEN** the file still begins with this comment

#### Scenario: Comment about a function
- **WHEN** a comment is right above the first function of an app, below its other settings, and the user resets the menu of this app
- **THEN** the comment is gone

### Requirement: Resetting a function
The page of a function SHALL have a button that brings back its default, if there is a ready-made function with the title that it had when the page was opened: first one of the menu's own default, and else one of the list. It SHALL bring back everything that this version of odial knows about the function, and SHALL only work if something of that differs. Settings that it does not know SHALL stay, as with every other change of a function. The menu SHALL only change when the page is finished.

#### Scenario: Volume
- **WHEN** Volume has another shortcut, another title is entered and Ctrl is chosen, and the user resets it
- **THEN** the page shows Volume with its built-in shortcuts and without a key

#### Scenario: Function of a layout
- **WHEN** the user resets Zoom in the menu of an app whose layout has its own Zoom
- **THEN** it gets the shortcuts of that layout, and not those of the list

#### Scenario: Cancelled
- **WHEN** the user resets a function and cancels
- **THEN** the function is as it was before

#### Scenario: Own function
- **WHEN** the user opens a function with a title that no ready-made one has
- **THEN** there is no such button

### Requirement: Start that is switched off
On Windows, the settings window SHALL say on the pages for the menus that odial does not start at sign-in, if the user has switched that off for their account or an administrator for all accounts. A message about something that the user has just done, or about changes that are not saved, SHALL come first. If nobody has switched it off, or if no installer has set up the start, the window SHALL NOT say anything about it there.

#### Scenario: Switched off for the account
- **WHEN** the user has switched the start off and opens the window later
- **THEN** the window says at the bottom that odial does not start at sign-in, and names the page where this can be changed

#### Scenario: Something else to say
- **WHEN** the start is switched off and the user changes a menu
- **THEN** the window says what is not saved, and says it about the start again after saving and choosing another menu

#### Scenario: Built without the installer
- **WHEN** Windows does not start odial because it was never installed
- **THEN** the window says nothing about the start

### Requirement: Explaining a start that is switched off
The page for the dial on the screen SHALL say below the switch for the start what it means that it is off, also if Windows shows its own switch as on. If an administrator has switched the start off for all accounts, the page SHALL say this in place of the switch, and SHALL have a button that opens the page of Windows with this setting, which Windows calls Startup Apps.

#### Scenario: Own switch
- **WHEN** the switch is off
- **THEN** the page says that odial does not start at sign-in, even if Startup Apps shows it as on, and that it starts when the user saves a change in this window

#### Scenario: Switched off in Windows
- **WHEN** odial is switched off under Startup Apps, and the user opens the page
- **THEN** the page has no switch, says that the start is switched off for all accounts, and names Startup Apps

#### Scenario: Going there
- **WHEN** the user clicks on "Open Startup Apps", switches odial on there and comes back
- **THEN** the page has the switch of the account again, and odial starts at the next sign-in if that is on

### Requirement: Switching the start on again
Switching the start on in the settings window SHALL also start odial if it does not run. Switching it off SHALL NOT end it.

#### Scenario: odial does not run
- **WHEN** odial does not run and the user switches its start on in the window
- **THEN** the dial works without signing out

### Requirement: Asked to close by another program
On Windows, the settings window SHALL react to another program that asks all of its windows to close, such as the installer, as to a click on its cross. If it stays open after that, it SHALL go on showing the results of what the user does, and SHALL close with its cross. This SHALL also apply while the window is opening.

#### Scenario: Nothing to save
- **WHEN** the installer asks the window to close and there are no unsaved changes
- **THEN** the window closes by itself

#### Scenario: Kept open
- **WHEN** the window asks about unsaved changes because of the installer, and the user cancels both
- **THEN** a switch in the window still moves when the user clicks on it, and the window closes with its cross

#### Scenario: Still opening
- **WHEN** the installer asks the window to close before it is there
- **THEN** the window opens, and closes when it is asked again

### Requirement: Start at sign-in in the settings window
On Windows, the settings window SHALL have a switch for the start of odial at sign-in, which makes the same choice for the user's own account as `odial --autostart on` and `off`, and asks for no administrator. The switch SHALL only be there if Windows starts odial at sign-in at all.

#### Scenario: Switched off
- **WHEN** the user switches the start off in the window
- **THEN** that is saved at once, the window says that odial goes on until the user signs out, and it does not start at the next sign-in of that account

#### Scenario: Cannot be saved
- **WHEN** the choice of the user cannot be written
- **THEN** the window says why, and the switch shows what still is the case

#### Scenario: Switched with the command
- **WHEN** the user runs `odial --autostart off` while the window is open, and goes back to the window
- **THEN** the switch is off

#### Scenario: Nothing starts odial
- **WHEN** odial was built without the installer, or an administrator has switched its start off for all accounts
- **THEN** the window has no switch for it

### Requirement: New window in front on Windows
On Windows, once a new settings window has been in front, it SHALL NOT raise itself any more. What the user chooses after that stays in front, also while the settings are still opening.

#### Scenario: Another window chosen meanwhile
- **WHEN** the settings open in front, and the user clicks on another window before the settings have finished opening
- **THEN** that window is in front, and stays there

### Requirement: Setting up a wheel
On the page for a function, the user SHALL be able to choose that it is for a radial menu, besides turning and pressing. They SHALL then choose what opens the wheel, what points in it and, for the cursor and the mouse, how far. The window SHALL NOT choose a button itself, and SHALL say what is missing until the user has.

#### Scenario: New wheel with Tab
- **WHEN** the user adds an own function called "Weapons" to a game, chooses the radial menu, records Tab and saves
- **THEN** the file has `wheel = { hold = "KEY_TAB" }` for it, and the wheel works in the game

#### Scenario: No button yet
- **WHEN** the user chooses the radial menu and ends the page without a button
- **THEN** the page stays open and says that the button is missing

#### Scenario: Back to turning
- **WHEN** the user changes a function with a wheel to one for turning, chooses its actions and saves
- **THEN** the file has the actions and no `wheel` for it

#### Scenario: Trying before saving
- **WHEN** the user has chosen another button, goes to the game without saving and touches the ring
- **THEN** the wheel uses the new button

### Requirement: Choosing that the cursor comes back
For a wheel that points with the mouse, the page SHALL have a switch for bringing the cursor back. It SHALL be off for a new wheel, and not be there for other ways to point.

#### Scenario: Switched on
- **WHEN** the user chooses the mouse, switches it on and saves
- **THEN** the file has `back = true` in the wheel

#### Scenario: Another way to point
- **WHEN** the user then chooses the cursor and saves
- **THEN** the file has no `back`

### Requirement: Finding the wheel
The list of ready-made functions SHALL begin with "Radial menu". Choosing it SHALL open the page for a new function that is for a radial menu already and has a name. Leaving that page with nothing changed SHALL NOT count as a change.

#### Scenario: From the list
- **WHEN** the user adds a function to a game, chooses "Radial menu", records Tab and ends the page
- **THEN** the menu of the game has the function "Radial menu", which opens with Tab

#### Scenario: Left again
- **WHEN** the user chooses "Radial menu" and closes the window at once
- **THEN** the window closes without asking about changes

### Requirement: Button that opens the wheel
The user SHALL be able to record any single key, also Shift, Ctrl or Alt alone, and to choose each button of the mouse and, on Linux, of an Xbox controller from a list. If a gamepad button is chosen and the user has not chosen what points, the right stick SHALL point. On Windows, the list SHALL have the five buttons that a mouse has there, and the page SHALL offer buttons and sticks of a controller only if the wheel has them, and then say that it does nothing there.

#### Scenario: Middle mouse button
- **WHEN** the user chooses "Middle mouse button"
- **THEN** the wheel has `hold = "BTN_MIDDLE"` and points with the cursor

#### Scenario: Left bumper
- **WHEN** the user chooses "LB" on Linux
- **THEN** the wheel has `hold = "BTN_TL"`, and the page shows that the right stick points

#### Scenario: Alt alone
- **WHEN** the user records the button, presses the left Alt key and lets it go
- **THEN** the wheel has `hold = "KEY_LEFTALT"`

#### Scenario: Two keys
- **WHEN** the user records the button and presses Ctrl and Q together
- **THEN** the window says that a radial menu has one key, and goes on recording

#### Scenario: Another button from the file on Windows
- **WHEN** the file has a wheel with `hold = "BTN_TASK"`, and the user opens its page on Windows
- **THEN** the page shows it as chosen, and saving keeps it

#### Scenario: Controller from the file on Windows
- **WHEN** the file has a wheel with `hold = "BTN_TL"`, and the user opens its page on Windows and chooses the middle mouse button
- **THEN** the page first shows LB and the right stick and says that this does nothing there, and afterwards shows neither of them and points with the cursor

### Requirement: Functions with a wheel
The list SHALL show a function with a wheel like the others and name its button. Changing something else SHALL keep the wheel with its comments and with settings that this version does not know. On Windows, the list SHALL say of a wheel with a button or a stick of a controller that it only works on Linux.

#### Scenario: Renamed
- **WHEN** the user renames a function with a wheel and saves
- **THEN** the file has the new title, and `wheel` is unchanged with its comments

#### Scenario: File on Windows
- **WHEN** the file has one wheel with Tab and one with `hold = "BTN_TL"`, and the window is used on Windows
- **THEN** the list names both buttons, and for the second one that it only works on Linux, and saving keeps both

### Requirement: Choosing whether a function shows the dial
The page for a function that turns or is for a radial menu SHALL have a switch for whether the dial is on the screen while the function is used. It SHALL be on for a new function, and SHALL NOT be usable while the dial is off for the app or for all. Only a change SHALL be written to the file.

#### Scenario: Switched off
- **WHEN** the user switches it off for one function and saves
- **THEN** the file has `show = false` for that function and for no other

#### Scenario: Switched on again
- **WHEN** the user switches it on again and saves
- **THEN** the setting is gone from the file

#### Scenario: Off for the app
- **WHEN** the dial is switched off for the app
- **THEN** the switch of its functions cannot be used

### Requirement: Choosing the dial of Windows for an app
On Windows, the page of an app SHALL have a switch for using the dial of Windows there, off unless the file says otherwise. While it is on, the page SHALL say what happens then, and SHALL NOT show the functions, what changes them, or the switch for the dial on the screen. The functions SHALL stay in the file. It SHALL be tried and saved like the rest of the page. On Linux, there SHALL be no such switch, and the setting SHALL stay in the file.

#### Scenario: Switched on
- **WHEN** the user switches it on for one app and saves
- **THEN** the functions of that app are not on the page any more, and the file has them and `windows_dial = true`

#### Scenario: Switched off again
- **WHEN** the user switches it off again
- **THEN** the functions are back, and the setting is gone if the file did not have it before, and otherwise it is `false`, with its comment

#### Scenario: App without functions
- **WHEN** the user adds an app that has no ready-made menu, switches it on and saves
- **THEN** the file has the app with `windows_dial = true` and no functions

#### Scenario: Off without functions
- **WHEN** the user switches it off for such an app and saves
- **THEN** nothing is written, and the window names the application

#### Scenario: Group without functions
- **WHEN** the menu has a new group without functions, and the user switches it on and saves
- **THEN** that group is gone, because nobody could see what keeps the menu from being saved

#### Scenario: Mistake in the functions
- **WHEN** the app has two functions with the same name, which odial refuses, and the user switches it on and saves
- **THEN** nothing is written, and the window says why and that the functions are there again when this is off

#### Scenario: What the page says
- **WHEN** the user switches it on
- **THEN** the page says that turning scrolls or does what the app uses it for, that holding the centre opens the menu of Windows, and that odial keeps the dial if the touchpad driver of ASUS is missing

#### Scenario: Other apps
- **WHEN** the user opens the page for all other apps
- **THEN** it has no such switch

#### Scenario: On Linux
- **WHEN** the file has the setting, and the user changes a function of that app on Linux and saves
- **THEN** the page shows no switch, and the file still has the setting

### Requirement: Renaming an app
The page of an app SHALL have a button that leads to a page for its name, which has the shown name in it. Keeping another name SHALL change only `name` in the file when the user saves. An empty name SHALL NOT be kept. A renamed app that is not saved SHALL be named by its new name, and not as removed.

#### Scenario: Renamed
- **WHEN** the user changes the name "(Unsaved) — Blender 5.3.1" to "Blender" and saves
- **THEN** the list and the heading show "Blender", and the file differs only in that name

#### Scenario: Installed program
- **WHEN** the user gives Firefox, which has no `name` in the file, the name "Browser" and saves
- **THEN** its entry has `name = "Browser"` and still matches the same windows

#### Scenario: Same name
- **WHEN** the user opens the page for the name and keeps it as it is
- **THEN** nothing has changed

#### Scenario: Renamed back
- **WHEN** the file has no `name` for Firefox, and the user calls it "Browser" and then "Firefox" again
- **THEN** nothing has changed

#### Scenario: Entries of a later version
- **WHEN** the file has two entries with nothing that this version can recognise an app by, and the user removes one
- **THEN** only that one is named as removed, and the other one is not marked

#### Scenario: Not saved yet
- **WHEN** the user has renamed Firefox to "Browser" and not saved
- **THEN** "Browser" is marked, and "Not saved: Browser" is beside the button

#### Scenario: All other apps
- **WHEN** the user opens the page for all other apps
- **THEN** it has no such button

### Requirement: Suggested name of an app
If a part of the window title, between dashes or upright lines, has the name of the program as a whole word, the question for a new app SHALL suggest this part, and the last one if there are several. A version or a kind of processor at its end SHALL be left out, as with installed programs. Otherwise the question SHALL suggest the whole title.

#### Scenario: Document that is not saved
- **WHEN** the question is about `blender.exe` with the title "(Unsaved) — Blender 5.3.1", which is not among the installed programs
- **THEN** it suggests "Blender"

#### Scenario: Game
- **WHEN** the question is about `BEGame.exe` with the title "Blue Estate - Chapter 2"
- **THEN** it suggests the whole title

#### Scenario: Number that belongs to the name
- **WHEN** the question is about `doom.exe` with the title "Doom 3"
- **THEN** it suggests "Doom 3"

### Requirement: Names of installed programs
An installed program SHALL be shown without a version and without the kind of processor, such as "(x64)", at the end of its name. A version has a point or begins with "v". If another program would then have the same name, both SHALL keep theirs.

#### Scenario: Krita
- **WHEN** the Start menu has "Krita (x64)"
- **THEN** the search and the list call it "Krita"

#### Scenario: Blender from the Store
- **WHEN** the Start menu has "Blender 5.3.1.0"
- **THEN** the search and the list call it "Blender"

#### Scenario: Other ways to write it
- **WHEN** the Start menu has "Player x64", "Editor - 1.2" and "Tool version 1.2 (64 bit)"
- **THEN** the search and the list call them "Player", "Editor" and "Tool"

#### Scenario: Two programs
- **WHEN** "Tool 1.2" and "Tool 1.3" are installed and their windows have different classes
- **THEN** both keep their whole names

### Requirement: Title and comment of a menu
The page of a menu SHALL have only a name as its title: that of the app, "All other apps", or that of the group. What the page is for SHALL be beside it as a comment, in smaller and paler text. While an app uses the dial of Windows, the sentence about that SHALL be the only comment. In the question for a new app, the title of its window SHALL be a comment below the name, unless it is the suggested name.

#### Scenario: App
- **WHEN** the user opens the menu for Blender
- **THEN** the title is "Blender", and the comment says that the dial has this menu while the app is active

#### Scenario: All other apps
- **WHEN** the user opens the menu for all other apps
- **THEN** the title is "All other apps", and the comment says when the dial has this menu

#### Scenario: Small window
- **WHEN** the window is as small as it can be, and the app has a ready-made menu
- **THEN** its name can be read, and the buttons are below it

#### Scenario: Title with more than the name
- **WHEN** the question is about Blender with the title "(Unsaved) — Blender 5.3.1", which is not among the installed programs
- **THEN** the field has "Blender", and a comment below it has the whole title

#### Scenario: Very long title
- **WHEN** that title has 1000 letters, and the window is as small as it can be
- **THEN** the comment has only the beginning of it, and the buttons can be used

### Requirement: Radial menus in layouts
A layout SHALL only have a radial menu that its program has by default, and that stays open while its button is held and takes the entry when the button is released. The button SHALL work on Linux and on Windows. The user SHALL be able to change, delete and reset the function like any other.

#### Scenario: Changed and reset
- **WHEN** the user has chosen another button for View in the menu for Blender, and resets that function
- **THEN** it has the button, the way to point and the other settings of the layout again

#### Scenario: Same on both systems
- **WHEN** a file with the layout for Blender from Linux is used on Windows
- **THEN** View works there too, and the log names no function that does nothing

### Requirement: View menu of Blender
The layout for Blender SHALL end with the function View. It SHALL hold the key left of the 1 on a US keyboard, which opens Blender's View menu at the cursor, point with the mouse and bring the cursor back afterwards. The dial SHALL NOT be on the screen while View is used.

#### Scenario: Adding Blender
- **WHEN** the user adds Blender
- **THEN** its menu has Frame by frame, Keyframes, Zoom, Undo and redo, Brush size and View, and nothing is written before saving

#### Scenario: Choosing a view
- **WHEN** the cursor is over the 3D view of Blender, and on Linux away from the edges of its window, the user opens View in the menu of the dial, touches the ring, slides to an entry of Blender's menu and lifts
- **THEN** Blender shows that view, and the cursor is where it was before the touch

#### Scenario: Nothing in the way
- **WHEN** the user opens View in the menu of the dial
- **THEN** the dial leaves the screen, and a press on the centre brings the menu back

#### Scenario: Blender added before
- **WHEN** the file already has a menu for Blender without View
- **THEN** the menu stays as it is, and the button for resetting it can be used
