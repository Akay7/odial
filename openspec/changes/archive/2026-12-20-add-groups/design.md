# Design

## Context

A profile is a list of functions. `Dial` keeps the number of the selected and of the open function in it, and the settings window addresses a list of functions by `Menu`: the normal one or that of an application.

## Goals / Non-Goals

**Goals:** one level of groups, with the same gestures as before.

**Non-Goals:** groups in groups; moving an existing function into a group; groups in the layouts for common programs.

## Decisions

- **A group is a function with a `function` list**, written as `[[default.function.function]]` or `[[app.function.function]]`. It sits in the menu like any other function, with a title and an icon, so nothing else about menus changes. A separate `[[default.group]]` list would lose its place among the functions.
- **A group is always a menu, even with one function.** A group that turned at once would need its own rule for the centre.
- **A group has nothing but a title, an icon and functions.** Everything else in it would do nothing, so odial refuses it.
- **`Feedback::View` names the group.** The numbers of the selected and the open function then count in the group's list. Closing, hiding in a menu, switching off and another profile forget the group, as they forget the selection. Hiding with a function open keeps both.
- **In the settings window, `Menu` gets a third case for a group** with its application and place. All changes to functions work on it without further code. Moving and deleting only happen in the main menu, where no group is chosen, so a place cannot become wrong.
- **New groups get one fixed icon.** The window does not let the user choose icons for other functions either; the file does.

## Risks / Trade-offs

- An older odial refuses a file with groups. → Only after going back to an older version; the message names the line.
