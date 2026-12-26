# Proposal

## Why

`add-modifier-keys` lets the user hold Shift, Ctrl or Alt and turn to use a function at once. Nothing on the screen says so. Whoever has not read the README does not find it, and whoever has chosen a key can forget which one.

## What Changes

- The menu on the screen lists the keys in its centre while nothing is selected, where nothing was before: "Hold and turn", then for example Shift with Volume.
- With a function selected that has a key, the centre says "or hold" and the key below its title. So the user learns the quick way when it would have helped.
- While a held key is in use, the key is above the title of its function.
- The settings window says in one sentence what the chosen key does, with the names of the key and the function. A menu without any key has a short tip that functions can have one.
- A desktop that does not tell which keys are held gets no such texts on the dial, because holding a key does nothing there.

Still, no function has a key until the user chooses one, as the owner decided. A dial without keys looks as before. There is no setting for the texts: they only appear where the centre has room.

The Python driver has nothing like it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `display-feed`: the keys in the messages.
- `on-screen-dial`: the keys in the centre.
- `settings-window`: explaining the keys.

## Impact

`src/{config,daemon,display,main,scheme}.rs`, `src/linux/modifiers.rs`, `src/windows/modifiers.rs`, `display/src/{look,message,picture}.rs`, `display/src/picture/keys.rs`, the settings window, the README and docs/features.md. The messages get optional parts, so programs of different versions still understand each other. This change builds on `add-modifier-keys`.
