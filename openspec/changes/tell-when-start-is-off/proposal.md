# Proposal

## Why

When the owner tried the installer, the start at sign-in was switched off in the settings window. Later odial did not run, and nothing in the window said why. It is worse if the start is switched off for all accounts in the settings of Windows: then the switch of the window is gone, without a word.

## What Changes

- If odial does not start at sign-in, the window says so at the bottom of the pages for the menus, as long as there is nothing else to say there.
- The page **Dial on the screen** says what that means below the switch. In the trial, Startup Apps showed odial as on while the switch of the window was off, and the owner asked how that is possible: they are two switches, and Windows does not know the one of the window. So the page says that too. If the start is switched off in the settings of Windows, the page says so in place of the switch, with a button that opens **Startup Apps**, where it can be switched on again. In the trial, the owner had to search for it, and Windows finds it by this name.
- An odial that no installer has set up still says nothing, because nothing is switched off then.
- Switching the start on in the window also starts odial, if it does not run. Otherwise whoever follows the message would still have no dial until the next sign-in.

Different from the Python driver on purpose: it has no settings window.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: a start at sign-in that is switched off is told.

## Impact

`src/windows/autostart.rs`, `settings/src/window.rs`, `settings/src/windows/service.rs`, their tests, the README and docs/features.md. On Linux systemd starts odial, and nothing changes.
