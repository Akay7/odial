# Spec Delta

## Purpose

Keeps odial and the dial that ASUS installs on Windows from reacting to the same touches, without taking anything from the user for good.

## ADDED Requirements

### Requirement: Telling the user
While the ASUS dial keeps odial from working, the settings window SHALL say so on every page and SHALL say how to switch it off. It SHALL look again whenever the user returns to the window.

#### Scenario: Opening the settings
- **WHEN** the ASUS dial runs and the user opens the settings window
- **THEN** the window names the ASUS dial as the reason why odial does not react, and menus can still be edited

#### Scenario: Mistake in the file
- **WHEN** the ASUS dial runs and the configuration file has a mistake
- **THEN** the window shows both

#### Scenario: Switched off meanwhile
- **WHEN** the user stops the service of the ASUS dial and returns to the open window
- **THEN** the window no longer mentions them
