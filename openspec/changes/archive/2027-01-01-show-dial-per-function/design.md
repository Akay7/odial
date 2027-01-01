# Design

## Decisions

### 1. Off anywhere means off

The dial is on the screen if all three agree: all apps, the app and the function. So each switch does one thing, and the settings can say when a function's own has no effect, as they already do for an app. To see the dial for one function of an app only, the user leaves the app on and switches the others off.

Not chosen: a function that brings the dial back in an app that is off. Then "off for this app" would not be true any more, and the setting would need three values.

### 2. Only what is shown changes

`display.rs` tells the display that there is nothing to show, as for an app with `show = false`, and reads no value. Touches and the time until the dial hides stay the same.

One thing in `Dial` changes. After the dial has hidden, a press first shows the open function again, and only the next one leads to the menu. Here the user would see nothing of the first one, and does not know that the time has passed. So one press always leads from such a function to the menu.

This also counts for a function that is used with a held key, and there for the time in which the key is used.

### 3. Not for groups and not on the page for pressing

A group is a menu, and a menu that nobody sees is of no use, so `show` is refused there like everything else that does not fit a group. A function for pressing runs from the menu and is never open there, so its page has no switch. If the file has the setting, it is kept.
