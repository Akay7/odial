# settings-window Specification Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
