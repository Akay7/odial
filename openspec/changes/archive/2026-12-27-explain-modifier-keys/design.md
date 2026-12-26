# Design

## Context

The dial on the screen gets messages that each describe the whole picture (`src/display.rs`, `display/src/message.rs`). It does not know the configuration of the functions. `Profile::quick` has the functions for the keys, its own and those of the default profile.

The owner has seen sketches of the three pictures: the list in the centre, "or hold" below the title, and the key above the title while it is held. After trying them, the owner wanted the key always after the name, at the bottom while it is held, and the value in the middle of the dial. That made the title and the value too high without a key, and the owner asked why the held key is shown at all, because whoever turns knows it already. So it is not shown any more.

## Decisions

### 1. odial says which keys to name, the display draws them

New optional parts of the messages:

- menu with nothing selected: `"keys": [["Shift", "Volume"], ["Ctrl", "Undo"]]`
- menu with a selection: `"key": "Shift"`

They are left out if there is nothing to name. Displays of earlier versions skip what they do not know, and a display of this version takes a missing part as "none". The names are the same on both systems and come from one place, `Modifier::label`, which the settings window uses, too.

Not chosen: sending the keys of all functions with each menu. The display would have to know when to show which.

### 2. Only what works is named

`HeldKeys` tells whether the desktop answers at all: on Windows always, on Linux as soon as KWin has offered the protocol, and not after the connection has ended. `daemon::operate` passes a change on to `Machine` before the effects of the touches, so that the first menu after the swipe is right. It does not wait for the change: nothing on the screen has to change by itself for it. So if the very first key is chosen while the menu is open on Linux, the menu names it from the next touch on that has an effect.

### 3. Pictures

The words "Hold and turn" and "or hold" are smaller than titles and in the colour of the title, a little transparent if the contrast allows that: at least 4.5 to 1, as for all texts. A key is a rounded rectangle with its name, in the same colour, with a weak filling. Every style uses its own colours, `minimal` puts its label behind everything in the centre. In the compact size, "Hold and turn" is left out with three keys, because the list would become too small to read.

The name always comes first. In the list, the keys are one below the other at the end of the lines, as in the menus of programs. An open function looks as before there were keys, with the title and the value in the middle together. So `classic` still looks as in version 0.3.0.

Not chosen: the held key in the centre, first above the title and then below the value. It says nothing new to somebody who holds it. It also needs room, so that the texts either are too high without a key, or move when one is pressed.

What turned out differently while drawing it:

- The list has the same size in all styles, also in those with larger texts, because longer titles need the room.
- In `dusk` the words are not transparent and the keys hardly filled, because its colours have no contrast to spare. In `minimal` the words are not transparent either, because nobody knows what is behind them.
- The label of `minimal` is a little closer to the texts at the sides if it is high, so that its round corners stay inside the centre.

### 4. The settings window

The hint below the keys has the title from the field above, so it changes while the user types. On Linux, KDE Plasma 6.6 is named in both cases: whoever opens a function that has a key already only sees that one.

The tip is below the buttons of the menu, where nothing follows, so that nothing moves. It is not in groups, and not where every function is only for pressing.

## Risks

- Somebody who knows the keys sees the list each time the menu opens. It is where nothing was before, and is gone with the first step on the ring.
- A held key on KDE Plasma works only while KWin answers. If the connection ends while the menu is open, the list stays until the next touch that has an effect.
