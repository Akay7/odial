# Design

## Context

KWin counts how often a key is pressed on all keyboards, so odial cannot let go of the Ctrl that the user holds. Everything that it presses arrives with Ctrl. For an application that is wanted: Ctrl and the wheel zoom. For a key that belongs to the desktop it is not, because Plasma has no action for Ctrl and Volume Up.

KWin offers `org.kde.KGlobalAccel` on the session bus. `getGlobalShortcutsByKey` names the actions of a key with its modifiers, as one number of Qt, and `invokeShortcut` of the component carries an action out, with everything that belongs to it, such as the display of the volume. Checked on Plasma 6.8: Volume Up has `increase_volume` of `kmix`, with Shift `increase_volume_small`, and nothing with Ctrl or Alt.

## Decisions

### 1. Ask Plasma instead of changing the volume

Not chosen: calling `wpctl` or the interfaces of PipeWire and PowerDevil. The step, the limit and the display on the screen would differ from those of the key, and each key would need code of its own.

### 2. Only keys that mean the same on every keyboard

`shortcuts.rs` has a table from the keys for volume, microphone, brightness, keyboard light and media player to the numbers of Qt. Letters are not in it: which number belongs to them depends on the layout, and shortcuts with them are mostly for the application, which should get the held key. A shortcut of several keys is pressed as before.

### 3. First the action with the held key, then the one without

So nothing changes for whoever uses Shift for steps of 1 %, or has given Ctrl and Volume Up an action in the system settings. Plasma also names shortcuts of programs that are closed or were removed. For a real key they do not count, so odial asks for each action whether its component is active. If nothing is left, or Plasma refuses the question, odial presses the key as before, because an application may use it.

If carrying out fails, odial does not press the key as well: the action may have happened.

### 4. Asked with every step

The user can change shortcuts at any time, and programs add theirs after signing in. A question takes about a millisecond, and there are a few for each step. The answers are awaited in a task of their own, in the order of the steps, so that the dial never waits for the desktop.

A step has half a second from the turn of the finger until Plasma has said what it does. After that it is left out, neither carried out nor pressed. Otherwise, a Plasma that hangs would leave steps for half a minute, which end up in the session of another user who has come to the screen meanwhile.

### 5. `Output` knows the held key

`Output` on Windows already asks which keys are held. On Linux it gets the receiver that `Modifiers` has, so `Dial` and `Effect` stay as they are. The key is known as long as the configuration has a function with a key, also for a function that is used from the menu. The task shares the open `/dev/uinput` with `Output` for the keys that it has to press itself.

`daemon::operate` asks its `Presence` before the step, as for all others. It is not asked again in the half a second that a step may take.

## Risks

- The interface belongs to KDE. If it changes, the question fails and odial presses the key as before.
- An application that keeps all shortcuts for itself, such as a remote desktop, does not get these keys while one is held. Plasma does them instead.
- While the screen is locked, Plasma lets only some shortcuts through, among them those for the volume. odial does not know about the lock on Linux, so there it also carries out an action that the user has given to a media key. Commands of functions are no different.
- Plasma only tells whether a whole component is active. A single leftover shortcut of one that runs, such as that of a KWin script that was removed, still takes the key.
