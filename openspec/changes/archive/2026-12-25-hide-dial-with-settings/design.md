# Design

## Decisions

- **The KWin script tells it.** The lock says that a window is open, but not how it is shown, and a Wayland window does not learn for sure that it is minimised. The script already runs in KWin and knows the settings window by its class. It reports only when the answer changes, with a D-Bus method of its own, so the report of the active window stays as it is.
- **The lock still decides whether a window is open.** Being hidden only takes its effect away. So a window that KWin does not show yet, a KWin without the script and other desktops behave as before.
- **The times start again at the moment of minimising.** Otherwise the dial could go at once, because the time that is running then began at any moment before.
- **Hidden means minimised.** A window that is covered is not hidden: finding that out is not reliable, and the dial has to stay while the settings are beside the program.

## Risks

- If KWin ends while the settings are minimised, odial takes them for hidden until the script runs again. It is loaded again as soon as KWin is back.
- After a click on the dial, KWin needs a moment to show a minimised window. If the time of the dial ends just then, the dial leaves; a touch brings it back.
