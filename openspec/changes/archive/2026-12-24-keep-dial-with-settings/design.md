# Design

## Context

Three things take the dial away when the settings open: the display hides it at the click, `Dial` hides it after `hide_after`, and `Dial` switches it off after `idle_timeout`. Every settings window holds a shared lock on a file in the runtime directory, which the display already uses to avoid a second window.

## Goals / Non-Goals

**Goals:** the user sees the dial with the menu of their application while they change it.

**Non-Goals:** showing changes before they are saved; showing the menu of the application that is chosen in the settings window; opening the dial together with the settings.

## Decisions

- **odial looks at the lock when a time runs out.** If a settings window is open, `Dial` starts its unused times again instead of hiding or switching off. So nothing has to be watched, it works without KDE, and `Dial` stays pure: `operate` asks and tells it. The hold on the corner icon is not affected.
  - After the window closes, the dial therefore stays for at most one more `hide_after`.
- **The display takes the lock and hands it to the window it starts,** as its standard input. A settings window needs a moment until it has a lock of its own, and the dial could hide in that moment. The lock ends with the window, also after a restart of the display.
- **The settings window is left out in `kde`,** where window reports arrive, by its class `odial-settings`. The rest of odial does not need to know about it.
- **The display moves to the layer `top` while a settings window is open; the KWin script keeps the active settings window above others.** On the layer `overlay`, where the dial normally is, no window can cover it. A Wayland window cannot raise itself above others, but the script in KWin, which already follows the active window, can do it.
  - Only while it is active, so that the settings window does not stay in the way of other programs.
  - The display looks at the lock every half second while the dial is on the screen, and not otherwise. So it also notices settings that were opened from the program menu, or closed.
  - Alternative: the layer `bottom`. The dial would then be below every window, and a maximised Firefox would hide it.
- **The number of touches leaves the messages,** together with the code in both programs that only served the hiding after a click.

## Risks / Trade-offs

- How KWin stacks the layer `top` and windows that are kept above is not yet tried. → Task 1.1 checks this first. If it does not work, the design is revised.
- On the layer `top`, a full-screen window can cover the dial while the settings are open. → The dial goes back to `overlay` when they close.
- A click on the dial, or dragging it, puts it in front of the settings window, because KWin raises what is clicked. → A click on the settings window puts that in front again, as with any two windows.
- If odial stops while the settings window is active, that window stays above others until it is closed. → It is open only for a short time.
- On other desktops than KDE nothing raises the settings window, so the dial can cover it. → The dial can be dragged away.
- A forgotten settings window keeps the dial lit. → It switches off as usual once that window is closed, or at the corner icon.
