# Proposal

## Why

One setting that odial does not know makes it refuse the whole configuration. Whoever goes back to an earlier version, for example because a newer one was only tried, has no dial at all until the file is corrected by hand. This happened with `show`, `style` and `size`, which 0.3.0 does not know.

## What Changes

- odial, the dial on the screen and the settings window skip settings that they do not know, and use the rest of the file.
- An unknown `style`, `size` or `position` counts as left out, so the default is used.
- A function or an application that cannot work without what was skipped, such as a function with a new kind of action, is left out.
- odial names what it skips, with the line, in its log and with `--check`. The settings window shows it, and keeps it when saving.
- Other mistakes are refused as before, such as wrong TOML, a key that does not exist or a negative time.
- Regression tests with files of the earlier releases and with one of a later version.

A misspelled setting does not stop odial any more, but is reported. 0.3.0 and earlier stay as they are.

Different from the Python driver on purpose: it has no such check.

## Capabilities

### New Capabilities

### Modified Capabilities

- `configuration`: unknown settings and choices are skipped instead of refused; files of other versions work.
- `daemon`: reports what is skipped.
- `settings-window`: shows and keeps what is skipped.

## Impact

A new module `skip` and `config` in `odial`; `document` and `window` in `odial-settings`; the README. No new dependency.
