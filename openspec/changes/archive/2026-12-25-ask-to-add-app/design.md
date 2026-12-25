# Design

## Decisions

- **The same kind of dialog as for closing**: above the page, nothing else reacts, Enter is the main choice and Escape the other. If the user closes the window meanwhile and there are unsaved changes, that question is asked first.
- **It lies above the page and is not one**, so that an open group is still there after **Not now**. From the search and the page for the dial, the window changes to the menu for all other apps, as before.
- **The name that was entered stays** if the user goes back to the same app and clicks on the dial again. For another app, the dialog is about that one.
- **It is no unsaved change** while the dialog is open, because nothing has been added yet.
- **The desktop of KDE is left out by its classes**, `plasmashell` and `org.kde.plasmashell`. Without that, a click on the dial with no window open would ask to add the desktop. An entry for it can still be written by hand.
- **No shadow around the dialogs.** The software renderer of iced 0.14 does not limit a shadow to the part that it draws again, so each blink of the text cursor made the dialog darker. The frame and the darker page behind are enough.

## Risks

- Someone who opens the settings for another reason, from an app without a menu, has to close the dialog first. That is one key or one click.
