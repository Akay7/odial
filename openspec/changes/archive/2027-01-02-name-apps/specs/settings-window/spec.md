# settings-window Specification Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
