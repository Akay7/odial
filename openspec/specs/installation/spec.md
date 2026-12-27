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

### Requirement: Installer for Windows
One installer SHALL install all programs for all accounts of the computer, with an entry for the settings window in the Start menu and one among the installed apps. It SHALL ask for administrator rights once, and SHALL NOT pass them on: the programs SHALL run without them. Only an administrator SHALL be able to change the installed files.

#### Scenario: Fresh installation
- **WHEN** the user runs the installer and accepts
- **THEN** the dial works without signing out, and "odial settings" is found in the Start menu

#### Scenario: Account without administrator rights
- **WHEN** a user without administrator rights runs the installer and an administrator types their password into the prompt
- **THEN** odial runs for that user, and not for the administrator

#### Scenario: Started as administrator
- **WHEN** the installer itself was started with "Run as administrator"
- **THEN** odial does not run with these rights, and the installer says that it starts at the next sign-in

#### Scenario: Update
- **WHEN** a newer installer runs while odial and the settings window are open
- **THEN** the programs are replaced without a restart of the computer, odial runs again, and the configuration is kept

#### Scenario: Changes that are not saved
- **WHEN** a newer installer runs with its window while the settings window has changes that are not saved
- **THEN** the user can save them, or stop the installer before it changes anything

#### Scenario: Update with another account signed in
- **WHEN** a newer installer runs while odial also runs for another account that is signed in
- **THEN** the programs are replaced, and that account has the new odial from its next sign-in on, unless its user has switched the start off

#### Scenario: A file cannot be replaced
- **WHEN** a newer installer has ended odial and then cannot replace all files
- **THEN** it says that it has to be run again, and odial runs again if it ran before

#### Scenario: Unsafe folder
- **WHEN** somebody names a folder outside of Program Files on the command line of the installer
- **THEN** the installer refuses it and changes nothing

#### Scenario: Unsupported Windows
- **WHEN** the computer has a Windows older than Windows 11 24H2
- **THEN** the installer says so and changes nothing

### Requirement: Uninstalling on Windows
Uninstalling SHALL stop the programs of odial in all accounts and remove all programs, entries and the start at sign-in. The configuration of the accounts SHALL stay.

#### Scenario: Removed and installed again
- **WHEN** the user uninstalls odial and installs it again later
- **THEN** no file of odial was left in the program folder in between, and the menus are as before

#### Scenario: Another account is signed in
- **WHEN** odial also runs for another account while it is uninstalled
- **THEN** it ends there too, and no file is left

#### Scenario: Windows does not say what runs
- **WHEN** the uninstaller cannot find out which programs run
- **THEN** it says so, removes what it can, and brings the ASUS dial back if the installer had switched it off

### Requirement: Start at sign-in on Windows
On Windows, odial and its display SHALL start when an account signs in, without that account installing anything. An administrator SHALL be able to switch the start off for all accounts in the settings of Windows. Every user SHALL be able to switch it off for their own account with `odial --autostart off`, without administrator rights, and on again with `odial --autostart on`. The settings window offers the same.

#### Scenario: New account
- **WHEN** an account that has never used odial signs in
- **THEN** the dial works with the default configuration

#### Scenario: Switched off for all
- **WHEN** an administrator switches odial off under the startup apps of Windows
- **THEN** it does not start at the next sign-in of any account

#### Scenario: Switched off for one account
- **WHEN** a user without administrator rights runs `odial --autostart off`
- **THEN** odial does not start at the next sign-in of that account, still does in the others, and starts when that user saves in the settings window

#### Scenario: Update of an account without odial
- **WHEN** a user has switched the start off, odial does not run, and the user runs a newer installer
- **THEN** odial does not start for that user

#### Scenario: Update while odial still runs
- **WHEN** a user has switched the start off, odial still runs, and the user runs a newer installer
- **THEN** odial runs again afterwards, and does not start at the next sign-in

### Requirement: Licences in the installer
The installer SHALL install the texts of the licences that its programs, fonts and icons are passed on under, and the notices of everything that is built into them. It SHALL NOT contain fonts, icons or logos that may only be used with permission of Microsoft.

#### Scenario: Library without a licence text
- **WHEN** a library in one of the programs comes without a licence text
- **THEN** the installer is not built
