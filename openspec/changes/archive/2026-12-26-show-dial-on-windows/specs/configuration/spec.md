# Spec Delta

## ADDED Requirements

### Requirement: Icons on Windows
On Windows, an icon that is only a file name SHALL be looked for among the icons that come with odial, and nowhere else. An icon on another computer or a network drive SHALL NOT be opened. The built-in functions, the ready-made ones and the ready-made menus SHALL use these.

#### Scenario: Built-in function
- **WHEN** the dial opens without a configuration file
- **THEN** Scroll, Volume and Brightness have an icon each

#### Scenario: Configuration from Linux
- **WHEN** an icon is a path that does not exist on Windows
- **THEN** the dial shows the title of that function instead

#### Scenario: Unknown name
- **WHEN** an icon is a file name that odial has no icon for
- **THEN** the dial shows the title of that function instead, also if a file with that name is in the current folder

#### Scenario: Icon on another computer
- **WHEN** an icon is a path to a computer in the network, and that does not answer
- **THEN** the dial shows the title of that function instead, without waiting for it

### Requirement: Same file on both systems
A configuration that one system accepts SHALL be accepted by the other. The styles `kde` and `windows` SHALL both mean the colours of the desktop that odial runs on.

#### Scenario: File from Linux
- **WHEN** a file with `style = "kde"` is used on Windows
- **THEN** the dial has the colours of Windows

#### Scenario: File from Windows
- **WHEN** a file with `style = "windows"` is used on Linux
- **THEN** the dial has the colours of the KDE colour scheme

## MODIFIED Requirements

### Requirement: Style setting
The section `[display]` SHALL accept the setting `style`, which is one of `classic`, `dusk`, `kde`, `windows`, `light` and `minimal`. It SHALL be `classic` by default on Linux and `windows` on Windows.

#### Scenario: Left out
- **WHEN** the configuration does not mention `style` on Linux
- **THEN** the dial looks as it did before there were styles

#### Scenario: Unknown style
- **WHEN** the style is none of these
- **THEN** the style is the default one, and the setting and its line are reported

#### Scenario: Left out on Windows
- **WHEN** the configuration does not mention `style` on Windows
- **THEN** the dial has the colours of Windows
