# Proposal

## Why

Every other stage needs the touchpad geometry and the user's functions. The Python driver keeps them in executable Python layout files, which are easy to break and mix hardware facts with personal shortcuts.

## What Changes

- Add a TOML configuration with settings, an optional layout and per-app functions.
- Ship built-in defaults, so odial works with no configuration file.
- Reject invalid configuration with a message that names the problem.

Different from the Python driver on purpose:

- An app has a list of functions. One function is used directly; several form a menu. There is no separate "multi-function mode".
- Apps match on window class or executable. Matching on the title is a separate, explicit field, because a terminal title that contains "firefox" is not Firefox.
- Functions have their own threshold: scrolling and volume step every 30 degrees instead of 90.
- Whether the dial is on is runtime state and is not written to the configuration.

## Capabilities

### New Capabilities

- `configuration`: settings, touchpad layout and per-app functions, and how they are validated.

### Modified Capabilities

## Impact

New `config` module. New dependencies: `serde`, `toml`, `evdev` (key names), `thiserror`.
