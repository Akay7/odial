# Design

## Context

A press of the centre acts when the finger lifts. A click on the dial is handled by `odial-display`, which starts `odial-settings`, or `odial-settings --raise` if a window is open.

## Decisions

- **The hold acts after a second, while the finger is still down**, like the hold on the corner icon, so that the user sees that it was long enough. The rest of that touch does nothing.
- **A fixed second.** `activation_time` is for the corner icon. Someone who has made that very short would open the settings with every press.
- **It is a new effect of the dial**, and goes through `daemon::operate` like the others, so it only happens while the user is at the screen.
- **odial starts the settings, not the display.** The display may not run, or the picture may be off, and its messages only describe a picture. The settings run without the rights of odial, like the commands of the user.
- **One implementation.** The lock and the search for the program move to the library, so that a hold finds a window that a click has opened, and the other way round.
- **odial tells the display whether another window is active.** The display has to be on a lower layer while the settings are in front, because they cannot be above it otherwise. Until now it is there as long as they are open. With the news from odial it only is while they are the active window. Without news, as on other desktops, it stays as it is now.

## Risks

- KWin might not give the focus to a window that a program in the background starts. The system test has to show it with a full-screen window; if needed, the script that raises the window also runs after it has opened.
- A window that has just become active is behind the dial until the display has the news. The message uses the value that is already shown, so it does not wait for a command.
- Some users may rest the finger on the centre before they decide. They get the settings, which they can close again.
- The time of a touch is when odial reads it, as for the corner icon. If the computer stalls for a second just then, a short press can count as a hold.
