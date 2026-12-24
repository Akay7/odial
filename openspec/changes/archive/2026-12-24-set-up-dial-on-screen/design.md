# Design

## Decisions

- **`show = false` is handled by `odial-display`, not by stopping its service.** The settings window would otherwise have to switch a service on and off, which an administrator may have set up for every account. A display that waits uses about 6 MB.
- **odial itself does not know about `show`.** It keeps sending messages, as it does to a display that shows nothing. So the menu works in the same way with and without the picture, and there is no second set of rules.
- **Two tabs at the top of the window, "Apps" and "Dial on the screen".** These settings do not belong to an app, and in the list of apps the page looked like one.
- **A change on the page is written into the text of the file, not into the document with the unsaved menus.** The same change is then made there too, so both stay in step.
- **Every valid number is saved while the user types.** On the way to 10 the time is 1 for a moment. That does no harm, because the dial stays while the window is open.
- **The window still writes only what was changed.** A file without `[settings]` or `[display]` gets that section only when the user changes something in it.

## Risks / Trade-offs

- Without the picture the user does not see which function is chosen. → The page says so beside the switch.
- Without the picture there is nothing to click on to open the settings. → They are in the program menu, which the page also says.
- odial still runs the commands for current values, such as the volume, although nobody sees them. → They only run while the dial is used.
