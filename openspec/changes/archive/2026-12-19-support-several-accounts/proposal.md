# Proposal

## Why

Every account on the computer should be able to use the dial with its own configuration, without installing anything itself. The touchpad is shared, though: an odial that another account left running, or started remotely, must not react to the touches of whoever sits at the screen, nor send keys into their session.

## What Changes

- Every account may start the installed program. A root step is needed once per computer, and nothing per account.
- The service is installed for all accounts and starts at login. Running `odial` by hand works as well.
- odial asks logind whose session is at the screen. While that is another user, it ignores touches and leaves the light, the pointer and the keys alone. If it cannot find out, it ends.
- The on-screen dial only gets messages if it belongs to the same account.
- If the touchpad may not be opened, the error says that odial has to be set up once.

Different from the Python driver on purpose: that one does not look at who is at the screen.

Not covered: `dialpad_ui.py` uses one fixed socket for the whole computer, so only one account at a time can have an on-screen dial.

## Capabilities

### New Capabilities

### Modified Capabilities

- `daemon`: pausing while another user is at the screen.
- `installation`: who may start odial, and the service for all accounts.
- `display-feed`: only for the same account.

## Impact

New `session` module; `daemon`, `display` and `main`. No new dependencies. odial now needs logind.
