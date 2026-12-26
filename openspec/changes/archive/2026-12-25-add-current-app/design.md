# Design

## Context

odial keeps the class, executable and title of the window that was used last, also while the settings window is active. The settings window only gets the number of its menu, when it opens and after each click on the dial.

## Decisions

- **No knowledge of any game store.** Reading the files of Steam was tried first. It only helps with Steam, needs exceptions for its tools, and follows files that others define. The price of this way is that the app must run once.
- **The window is asked for on its own.** `org.odial.Settings` gets a method for the class, executable and title. The settings window calls it when it opens and after each `Recalled`. `Current`, `Recalled` and `Show` stay as they are, and with an odial that does not have the method there is just no offer.
- **What is saved is the class**, because it is the same for every start of a program. Only without a class it is the path of the executable. A window with neither gets no offer.
- **Installed programs keep their entry.** If the class is one of the classes of an installed program, ignoring case, the entry is the same as from the search, with its ready-made menu and without `name`. Only the whole class counts, so that a game does not become another program with a similar name.
- **The user confirms the name.** The title of a game is its name, but the title of an editor is the name of a document. A field with the title in it covers both without guessing.
- **One rule for numbers.** A pattern ending with a digit fits where no other digit follows. It is for classes and executables and not for titles, and it does not name Steam. The same function in `odial::config` serves odial and the settings window, so the two cannot disagree.
- **The offer follows the menus in the window**, saved or not: it goes when the app is added, and comes back if the app is removed.

## Risks

- A game in full screen could stay above the settings window. KWin should put the active window above it, but this has to be tried with a real game.
- Some programs share a class, such as several that run in Java. Their menu then applies to all of them, as with an entry written by hand.
- Any program of the same user can ask odial for the class, executable and title of the window that was used last. It could already learn them from KWin.
- An AppImage without a class has another path at each start, so its entry would not fit again.
