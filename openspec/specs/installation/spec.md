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
The settings window SHALL be installed without extra rights and SHALL appear among the desktop's programs. It SHALL be called "odial settings" there, in its title bar and wherever the system shows a name for the program. odial SHALL work without it.

#### Scenario: Opening
- **WHEN** a user searches for "odial" or "dial" in the program menu
- **THEN** the settings window is found and opens for that user's own configuration

#### Scenario: Another dial on the computer
- **WHEN** the program menu also has an app of the manufacturer for its own dial
- **THEN** the name of the settings window shows that it belongs to odial

### Requirement: Settings survive a restart
Restarting the display service SHALL NOT close a settings window that the display has opened.

#### Scenario: Saving
- **WHEN** the user opens the settings with a click on the dial and saves
- **THEN** the dial uses the new menus, and the settings window stays open

### Requirement: openSUSE package
One openSUSE package SHALL install all programs, the settings window with its entry among the desktop's programs, the udev rules and the services with the same access rights as the manual installation. It SHALL create the group `odial` without members and SHALL load `uinput` at startup. It SHALL NOT switch the services on. It SHALL contain the texts of the licences that its programs are passed on under, and the copyright notices and licence texts of everything that is built into them.

#### Scenario: Fresh installation
- **WHEN** an administrator installs the package
- **THEN** only `/usr/bin/odial` gets the group `odial`, and the services start the programs in `/usr/bin`

#### Scenario: Settings window
- **WHEN** the package is installed and the user clicks on the dial or searches for "dial" in the program menu
- **THEN** `/usr/bin/odial-settings` opens, without extra rights and without installing anything else

#### Scenario: Library without a licence text
- **WHEN** a library in one of the programs comes without a licence text
- **THEN** the package is not built

### Requirement: Reloading the services
The services of odial and its display SHALL support reloading, so that a user can apply an edited configuration file without restarting them.

#### Scenario: Edited by hand
- **WHEN** both services run and the user edits the file and runs `systemctl --user reload odial odial-display`
- **THEN** both use the new configuration, and neither has been restarted
