# Design

## Context

Holding the centre already starts `odial-settings`, or `odial-settings --raise` if a window is open. Both came with 0.4.0 and were merged into the version for Windows, where they compile and open the window.

Windows has a rule against programs that push themselves to the front: `SetForegroundWindow` only works for the program that got the last input, or one that it has allowed. A click on the dial gives `odial-display` this right. A finger on the touchpad gives it to nobody, because the touches reach odial as raw input beside the usual way.

## Decisions

### 1. An empty mouse event before raising

If Windows refuses to raise the window, `odial-settings --raise` sends one mouse event without any movement or button and asks again. Its sender then counts as the program with the last input. PowerToys by Microsoft does the same to bring its windows to the front.

It is only sent after a refusal, and only by the settings program, which only runs because the user wants to see the window. A new window needs nothing: winit, which makes it, presses and releases Alt for the same purpose.

Not chosen:

- Alt, as winit does it: it opens the menu of some programs, and a game gets it.
- Attaching to the input of the active program (`AttachThreadInput`): it can block both if the other one hangs.
- Changing the setting of Windows for this rule: it belongs to the user.

### 2. Hidden settings from the windows of the program

`windows::settings` already finds the windows of the settings program. The settings are hidden if there is one and none is on the screen in its size. Windows of its own that nobody sees, and dialogs, do not count, as for raising.

`windows::window` looks when another window becomes active and when any window is minimised or restored. Looking through all windows took 0.3 ms on the PX13, so it is left out if only a title has changed, which some programs do many times per second. `events::seen` tells the difference.

### 3. Whole names for added apps

The class on Windows is the name of the program with an application id behind it, which can contain a version. Programs from the Start menu are saved as `=name`, and the app that was used last gets the same. All programs that share one file, such as Java games with `javaw.exe`, then share one menu. The path would not tell them apart either, and the title changes; `title` can still be written into the file.

The desktop, the taskbar and the Start menu already count as no window, so there is nothing to ask about.

## Risks

- An administrator prompt or a program that runs as administrator can refuse the empty event. Then the button of the window in the taskbar flashes, and the log says why, as before.
