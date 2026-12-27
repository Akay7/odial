# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Programs with a layout
There SHALL be layouts for Firefox, Chrome and Chromium, Microsoft Edge, Thunderbird, LibreOffice Writer, Calc and Impress, Shotcut, Kdenlive, Blender, GIMP, Krita, Inkscape, FreeCAD, Audacity, MuseScore, VLC, mpv, Okular, and Visual Studio Code with its open-source builds.

#### Scenario: Microsoft Edge
- **WHEN** the user adds Microsoft Edge
- **THEN** its menu has Scroll, Switch tab, Zoom and Volume

#### Scenario: Website as a program
- **WHEN** the user adds a website that Microsoft Edge has installed as a program
- **THEN** it has no layout
