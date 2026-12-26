# Design

## Context

The roadmap says that this needs read access to the keyboard. It does not:

- KWin tells with the Wayland protocol `org_kde_kwin_keystate`, version 5, whether Shift, Ctrl, Alt, Meta and AltGr are `unlocked`, `latched`, `locked` or `pressed`, and sends each change. From 6.6 on, every program may use it. From 6.3 to 6.5, KWin only offers it to programs whose desktop file asks for it, and finds that file by the path of the program, which it cannot read for an installed odial: that has more rights than the user's other programs. Up to 6.2, the protocol only has the locks. Checked in the sources of KWin 6.0, 6.2, 6.3, 6.5, 6.6, 6.7 and today's.
- Windows answers `GetAsyncKeyState` for each side of the three keys.

What the dial does is decided in `Dial`, which is pure. The display gets complete pictures from `display::feed`, which needs numbers for the functions of the current `Profile`.

**Non-Goals:** Meta or the Windows key, combinations of keys, a key for pressing the centre, keys other than modifiers, and a key that is needed to switch the dial on.

## Decisions

### 1. One key per function, which stays in the menu

`modifier = "shift"` at a function. The same function is then in the menu as before and also there for the key. So there is nothing new to set up, and what the key does can be seen in the menu.

Not chosen: a second pair of actions for each function (`shift = { clockwise = … }`), because it needs the function to be open, so it saves no way through the menu; and a list of its own, because most of these functions belong into the menu, too.

Meta and the Windows key are left out: letting them go alone opens the start menu. Exactly one key has to be held, so that shortcuts with two keys are free for later, and AltGr, which Windows reports as Ctrl and Alt, does nothing.

### 2. `Profile` knows its functions for keys

`Config::parse` gives each `Profile` a list `quick` with the functions for the keys: its own, those of its groups, and for the keys that are left those of the default profile. `Feedback` gets a way to name a function of this list, for the view and for the step. `display::feed` shows it like an open function. The messages to `odial-display` do not change.

### 3. The dial remembers what was there

`Dial` gets the held key like the time: from outside. While a function for a key is in use, `selected`, `opened`, `group` and `shown` keep their values, and going back is only another `View` or `Closed`. The use begins with a finger on the ring, not with the key: Shift is pressed all the time while typing, and must neither show the dial nor send a message.

A touch that has used the key does nothing more without it. Otherwise the rest of the movement would select something in the menu or turn the function that is open.

### 4. A part of `platform` for the keys

`platform::modifiers` offers the same on both systems: which keys are held now, and when that changes. `daemon::operate` asks before each group of touches, and waits for changes only while it matters: a finger is on the ring, or a function for a key is on the screen. It is asked for nothing if no `quick` list has an entry.

**Linux:** a Wayland connection without any window, from `wayland-client` with the protocol from `wayland-protocols-plasma`, read in the only thread with `AsyncFd`. It is made after odial has given its group up, as everything that the user controls, and only to the socket that `WAYLAND_DISPLAY` names. `WAYLAND_SOCKET` names an open file instead, and could name one of the devices that only odial may open. If KWin does not offer version 5, as before Plasma 6.6, the log says so once, and odial waits for the connection to end. When it has ended, or cannot be made, odial tries again after half a second, and then waits twice as long each time, up to 32 seconds.

**Windows:** `GetAsyncKeyState` for both sides of each key. There is no message for a change without a hook for the whole keyboard, which would see everything that is typed. So odial asks with each touch, and every 50 ms while a function for a key is on the screen and no finger moves. Windows gives no answer while a program of the administrator is active; then no key counts as held, and other keys do not reach that program either.

### 5. Own keys

KWin has one state for all keyboards, so it also reports Ctrl when the virtual device of odial presses it. Its shortcuts are pressed and released at once. So on Linux a change only counts when it has lasted for 30 ms. While fast steps keep changing it, the last one that has lasted stays. The user does not notice 30 ms, because the finger still has to move. If odial was busy and reads the press and the release of its own key late, neither counts.

On Windows a whole shortcut is sent in one call, and nobody can ask in between. But releasing Ctrl there also ends the Ctrl that the user holds. So `Output` leaves out the keys of a shortcut whose modifier is held on either side.

If the user lets Ctrl go in the microseconds between this question and the shortcut, the application gets the letter alone. Pressing the Ctrl of the other side instead would avoid that, but some programs treat the right Ctrl in another way, and for Alt it would be AltGr. So this stays.

### 6. The held key reaches the application

Shift and the wheel scroll sideways in most programs, and Ctrl and the wheel zoom. That is as with a mouse, and useful. A shortcut with other modifiers changes: Shift with the shortcut Ctrl + Z is Ctrl + Shift + Z. Windows could release the held key for a moment, KWin could not: it counts how often a key is pressed on all keyboards. Both systems should do the same, so neither does. The README says which key fits: one that belongs to the shortcut, or any for the wheel and commands, and on Windows also for the volume and the brightness. KDE Plasma compares global shortcuts with all keys that are held: with Shift, the keys for volume and brightness make steps of 1 %, and with Ctrl or Alt they do nothing.

### 7. The settings window

The dialog of a function gets a row "With a key held": none, Shift, Ctrl, Alt, in the look of each system. The hint below it names the version of KDE Plasma on Linux, because nothing else in the window would tell why a key does nothing. It is only there for functions that turn. A key that another function of the menu has is refused as a repeated title is. `Document` writes `modifier` like the other settings, without touching anything else.

## Risks

- The protocol belongs to KDE, and could change or be restricted again. Then the keys stop working, and the dial works as without them.
- The Linux part can only be tried in the virtual machine or on a computer with Plasma. The laptop runs Windows now.
- Alt alone moves the focus to the menu bar of some programs when it is released. The README recommends Shift and Ctrl.
