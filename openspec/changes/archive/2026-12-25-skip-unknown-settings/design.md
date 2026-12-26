# Design

## Decisions

- **Take unknown settings out before reading.** The TOML library gives the file as tables with places. `skip` removes what is not known from them and notes the line; the rest is read as before. The known names come from the structs in `config`, so there is no second list to forget. The strict reading (`deny_unknown_fields`) stays, for a section that `skip` would not look at. The alternative, the crate `serde_ignored`, gives no lines, does not help with choices and actions, and would be one more dependency.
- **Leave out what cannot work.** A function whose only action is of a new kind would otherwise make the file invalid again. Doing nothing in the menu would look like a fault of the dial.
- **An application that is left out keeps its place.** The settings window names applications by their place in the file, also for the preview. So odial keeps an entry that is for no window and has the menu of all others.
- **Only what was skipped excuses a gap.** An application without `match` and without anything unknown is a mistake, as before.

## Rule for later versions

Add settings; do not give an existing one another type or meaning, because no earlier version could skip that.

## Risks

- A misspelled setting has no effect and does not stop odial. The settings window and the log name it.
- A group without functions that a later version uses in another way cannot be renamed in the window: it then looks like a new, empty one.
- If all functions of the normal menu are of a later version, the dial has the built-in menu while the window lists those of the file. The window names each one as left out.
