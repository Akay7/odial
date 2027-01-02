# Design

## Context

What was found out for `take-dial-from-windows` and matters here:

- Windows decides 40 to 50 ms after a window has come to the front who gets the dial.
- After odial has given the dial back, Windows may do nothing with it until another window comes to the front. That was seen twice.
- The driver reports the dial only while it switches it. Then `switch`, which the dial follows, has a value.

## Goals / Non-Goals

**Goals:** the dial of Windows in chosen apps, with one reaction to each touch everywhere.

**Non-Goals:** the dial of Windows in all apps, for which odial can be ended. Tools of odial in the menu of Windows. Choosing it for the window title alone is possible, as `title` in `[[app]]` allows it, but Windows may notice it late, see the risks.

## Decisions

### 1. A setting of the application, and not of a function

`windows_dial` is beside `show` in `[[app]]`. The functions of the app stay in the file, and work again as soon as it is switched off. Earlier versions skip the setting and say so.

None is needed. The settings do not show the functions of such an app, so nobody could add the first one. Where Windows has no dial, as on Linux, an app without any then has the functions for all others, as if it had no entry. Earlier versions leave such an entry out, which comes to the same.

A function "dial of Windows" in the menu of odial was the other way. It would need a touch to choose it, and no touch would be left to get back.

### 2. The pure dial knows it

`Profile::windows_dial` says what the user wants. `Dial` leaves it to Windows only if the driver switches the dial, because otherwise there is nothing to leave it to. That one rule covers Linux and the touchpad driver of Windows.

Meanwhile a touch of the dial only holds the pointer, because Windows scrolls what is below it. Nothing is selected, pressed or run, and the settings do not open. What is on the screen stays remembered, but the dial reports itself as closed. So after going back to another app, it is there again with the menu of that app, as with `show = false`.

### 3. Giving it back is what `main` already can do

`Desktop::dial` is true while odial's dial is on. It now becomes false also while the functions of such an app are in use. `radial::follow` then gives the dial back at once, and takes it again when another app comes to the front.

Windows decides 40 to 50 ms after the change, so giving back has to be faster. The log tells the time. If that is not enough, `Plan` can give the dial back with every window that comes to the front, before anybody knows which one it is. That costs nothing, because Windows has the dial for that moment anyway.

### 4. The settings window

A switch on the page of the app, only where `words::HAS_OWN_DIAL` says that the system has such a dial. Below it stands what happens then. While it is on, the rest of the page is gone: the functions, the buttons that change them, and the switch for the dial on the screen. The owner asked for that after trying it with the functions still there, because they do nothing. The new switch is the first on the page, so it stays where it is when the others go.

A new group without functions goes as well when the switch is turned on. Otherwise it would keep the file from being saved, and nobody would see it. Other mistakes in the functions stay, because deleting what the user has made would be worse. The message about them then says how to see the functions. While the page is open, the dial already follows it, as with everything that is not saved.

## Risks / Trade-offs

- [Windows does not react when odial gives the dial back without another window coming to the front: after the switch in the settings, or if only the title decides] → It does after the next change of the window. The README says so.
- [A touch in the moment of the change goes to the other dial] → As before with any other window, up to about 150 ms.
- [Apps of the Store tell later which app they are] → To be tried with one.
