# Design

## Decisions

### 1. The switch that is there

`radial-menu` hid the dial in every case, because one in the middle of the screen covers the menu of a game. That was a rule of its own for one kind of function, and the user could not change it. `show` of an app says the same already, and is meant for games that show themselves what is chosen.

Not chosen: a switch for each function, because nobody needs the dial for one function of an app and not for another; and `show = false` by itself for an app with a radial menu, because then the switch in the settings would say something else than what happens.

## Risks

- A dial in the middle of the screen covers the menu of a game until the user switches it off for that app or drags it away. The README says so.
- Where the dial is, the cursor and its clicks do not reach the app below. With a mouse button that opens the menu and the cursor on the dial, the app gets nothing, and the left button opens the settings or drags the dial. A place that `cursor` points to can also be on the dial, if `reach` is small, the window is not in the middle of the screen or the dial was dragged; with the defaults it is just beside it. The same two ways help, and the README says so.
