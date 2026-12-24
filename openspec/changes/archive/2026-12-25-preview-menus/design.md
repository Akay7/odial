# Design

## Decisions

- **The settings window talks to odial over the session bus.** odial already has the name `org.odial.Daemon` there for the script in KWin. It gets a second object, which tells the menu for the window that was used last and takes a preview. It does not tell which window that is.
- **A preview is the text of a whole configuration and the place of the chosen app in it.** odial reads it with the same code as the file, so there is one set of rules. It only takes the menus from it: the other settings are saved at once anyway.
- **A preview goes the same way as a reload.** Functions with other keys therefore work, and nothing else is needed for the device.
- **A window without unsaved menus only sends the chosen app.** So the file counts again after saving, also if someone changes it by hand while the window is open.
- **With `--config` the window has no preview,** because odial may use another file.
- **It lasts as long as the window's connection to the bus.** So it also ends if the window crashes, and no temporary file is left.
- **The file is not written before Save.** Saving every step would be simpler, but a mistake could then not be left behind by closing the window.
- **While another window is active, the dial follows that one, with the changed menus.** The user can try a change in the app that it is for, and then go back to the settings.

## Risks / Trade-offs

- Any program of the user can send a preview. → It can change the file and reload odial just as well. A preview gets no more rights than a reload: the built-in layout and the check who is at the screen stay.
- Without odial, or with an older one, there is no preview. → The window works as before, and odial gets the preview when it starts.
- With two settings windows, the one that was changed last counts, and the preview ends with it. The other one has none until its next change.
- The place of an app is looked up in what odial has read. If the file was edited by hand and not reloaded, that can be another app. → It only affects which menu is shown.
- Outside KDE Plasma odial does not know the active window. → The window opens on the menu for all other apps, and the dial shows the preview of that menu.
