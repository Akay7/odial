# Proposal

## Why

A function for the volume with the key Ctrl does nothing on KDE Plasma, and the same function works on Windows. odial sends `KEY_VOLUMEUP`, and Plasma compares its shortcuts with everything that is held: it has an action for the key alone and one for Shift with it, but none for Ctrl or Alt. The README only names this as a limit. The volume is what a held key is most useful for, so it should work with each of the three.

## What Changes

- On KDE Plasma, keys for the volume, the brightness and the media player work while Shift, Ctrl or Alt is held. odial then asks Plasma for the action of the key and lets Plasma carry it out, instead of pressing the key.
- An action that Plasma has for the held key together with this one comes first, as before. So Shift still changes the volume by 1 %.
- The README and the example configuration no longer say that only Shift fits.

Nothing changes on Windows, without a held key, or for other keys, scrolling and commands.

Different from the Python driver on purpose: that one only presses keys.

## Capabilities

### New Capabilities

### Modified Capabilities

- `actions`: media keys while a key is held.

## Impact

A new module `src/linux/shortcuts.rs`, `src/linux/{desktop,modifiers,output}.rs`, one line in `src/main.rs` with its counterpart in `src/windows/output.rs`, the README, `config/default.toml`, docs/features.md, and a test in the virtual machine. No new crates or rights: odial already talks to KWin over the session bus.
