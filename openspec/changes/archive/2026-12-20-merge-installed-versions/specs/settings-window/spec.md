# settings-window Specification Delta

## ADDED Requirements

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
