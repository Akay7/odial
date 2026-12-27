# Design

## Decisions

### 1. What the default is

- All other apps: the functions of the built-in configuration. They are written out with their comments, as when the user changes that menu for the first time.
- An app: the layout for the names in its `match`. This does not depend on whether the program is installed. A whole name such as `=msedge` counts without the sign. An entry that no layout fits has no default, and neither has one with `title`, which is only for some windows of a program.
- A function: by its title, because the file does not say where a function came from. A function that was renamed and saved is one of the user's own.

Not chosen: remembering the origin of a function in the file. It would be a setting only for this button, and missing in every existing file.

### 2. No question before it

Nothing is written before **Save**, the menu is marked as not saved, and the window can be closed without saving. **Delete** and **Remove app** do not ask either.

### 3. The page of a function

The parts that the page does not show, such as the icon, the value and the angle, come from the function that was opened. After a reset they come from the default. What the page compares with to find changes stays the function that was opened.

## Risks

- Other changes that are not saved are lost if the user undoes a reset by closing without saving. Saving before that avoids it.
