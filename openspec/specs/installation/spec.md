# installation Specification

## Purpose

Lets odial start with the desktop as an ordinary user, with access to exactly the devices it needs.

## Requirements

### Requirement: Device access
The udev rules SHALL give access to the input and `hidraw` devices of every supported touchpad and to `/dev/uinput` to the group `odial` only, and not to the user. They SHALL NOT open other input devices, such as keyboards. The installed program SHALL belong to root, SHALL NOT be writable by the user and SHALL be the only one that gets the group. Every account SHALL be able to start it.

#### Scenario: Supported touchpad
- **WHEN** odial has a layout for a touchpad
- **THEN** the rules cover that touchpad's input and `hidraw` devices

#### Scenario: Another program of the user
- **WHEN** a program other than odial opens the touchpad or its `hidraw` device
- **THEN** the system denies it

#### Scenario: Keyboard
- **WHEN** a keyboard is connected
- **THEN** the rules do not match it

### Requirement: Service
The service SHALL be installed once for all accounts, so that no account has to install anything. It SHALL start with the graphical session, SHALL stop odial before KWin, SHALL start odial again after a failure but not after one that only the user can fix, and SHALL leave applications that the dial started running.

#### Scenario: Configuration error
- **WHEN** odial ends with status 2
- **THEN** it is not started again

#### Scenario: Logout
- **WHEN** the user logs out during a dial touch
- **THEN** odial stops while KWin still runs, so that it can switch the touchpad on

#### Scenario: Touchpad lost
- **WHEN** odial ends because it lost a device
- **THEN** it is started again after a short delay

#### Scenario: New account
- **WHEN** an account that has never used odial logs in to Plasma
- **THEN** odial runs with the default configuration, or with the account's own if there is one

### Requirement: Display service
The display SHALL be installed as a program without extra rights, with a service for all accounts that starts with the graphical session and starts it again after a failure. The dial SHALL work without it.

#### Scenario: Login
- **WHEN** an account logs in to Plasma
- **THEN** its display runs, and appears when the dial is switched on

### Requirement: Settings program
The settings window SHALL be installed without extra rights and SHALL appear among the desktop's programs. odial SHALL work without it.

#### Scenario: Opening
- **WHEN** a user searches for "dial" in the program menu
- **THEN** the settings window is found and opens for that user's own configuration

### Requirement: Settings survive a restart
Restarting the display service SHALL NOT close a settings window that the display has opened.

#### Scenario: Saving
- **WHEN** the user opens the settings with a click on the dial and saves
- **THEN** the dial uses the new menus, and the settings window stays open
