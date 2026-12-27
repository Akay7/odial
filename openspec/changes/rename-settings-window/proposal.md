# Proposal

## Why

The settings window is called "Dial settings" in the program menu, but "odial settings" in its own title bar. The installed apps and the startup apps of Windows only know the name "odial". When trying the installer, the owner asked why it is called like that. On the PX13 there is also the "ASUS Dial & Control Panel" in the Start menu, so "Dial settings" could just as well belong to ASUS.

## What Changes

- The settings window is called **odial settings** everywhere: in the program menu of Linux and the Start menu of Windows, in what Windows shows for the program, in Setup, and in the documentation. Its title bar has this name already.
- On Linux, a search for "dial" still finds it, because the entry has this as a keyword. An entry in the Start menu cannot have keywords. Whether Windows finds it by "dial" has to be tried; it does by "odial".
- The program is still `odial-settings`. Nothing changes for the configuration, or for whoever starts it by a shortcut or a command.

An update of odial on Windows would leave the old entry next to the new one. No version with an installer has been published, so Setup does not clean this up. Uninstalling removes both.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `installation`: the settings window has one name everywhere, and it begins with odial.

## Impact

`dist/odial-settings.desktop`, `settings/build.rs`, `settings/src/lib.rs`, `settings/src/main.rs`, `packaging/windows/odial.iss`, `packaging/windows/test-installer.ps1`, their tests, the README and the docs. The plan `install-on-windows` names the entry too and is changed with it.
