# Design

## Decisions

- **KWin raises the window, by a small script.** On Wayland a program cannot do that itself, and the window does not know about the click.
- **The display starts `odial-settings --raise` for it.** That program talks to the session bus anyway, and the display stays small.

- **`--raise` asks odial, and odial tells the open window the menu.** odial knows the app, and the window already listens to it for the preview.
- **Only a click on the dial changes the menu.** Going back to the window in another way leaves it as it was, so that the user can look something up elsewhere. Neither does a click while the window is in front: the user is choosing a menu in it. `--raise` asks odial about that before KWin raises the window, and changes the menu only after KWin has taken the script.

## Risks / Trade-offs

- KWin reads a script a moment after it is told to. → `--raise` waits for a second before it removes the script.
- Other desktops have no such way. → There a click does nothing, as before, and the log says why.
