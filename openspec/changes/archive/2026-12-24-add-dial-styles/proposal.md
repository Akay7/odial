# Proposal

## Why

The dial on the screen has one look: dark, flat and always the same size. The owner wants to choose, and wants one style that comes close to the dial that ASUS shows on Windows, without copying it.

## What Changes

- The dial on the screen gets five styles:
  - **Classic**, the look of today, which stays the default.
  - **Dusk**, inspired by the dial of ASUS: a raised centre with depth, a ring with shades, and a warm colour for the selected part.
  - **KDE colours**, which follows the user's colour scheme.
  - **Light**, in fixed light colours.
  - **Minimal**, a thin ring with icons and the name on a small dark label.
- Apart from the style it gets two sizes, **Normal** and **Compact**, which is two thirds as wide. The new setting is `size` in the section `[display]`.
- The user chooses both on the page for the dial on the screen in the settings window. The new setting for the style is `style`, also in `[display]`.
- They apply at once, also to a dial that is on the screen, so the user sees it beside the settings.

This follows `set-up-dial-on-screen`, which adds the page.

Different from the Python driver on purpose: it has one look, whose colours can be changed one by one in its file.

## Capabilities

### New Capabilities

### Modified Capabilities

- `configuration`: the settings `style` and `size`.
- `on-screen-dial`: the styles and the sizes.
- `settings-window`: choosing a style and a size.

## Impact

`config`, `picture`, `place` and `overlay` in `odial-display`, `colours` and the new page in `odial-settings`, the default configuration, the README and the system tests. Existing configurations keep their look. Versions before this one refuse a file that contains `style` or `size`.
