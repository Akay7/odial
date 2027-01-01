# Design

## Context

The test program `examples/weapon_wheel.rs` takes the touchpad over and does this outside of odial. It showed:

- With a cursor that is put at an exact place, the wheel works in a game with Tab.
- Movements of the mouse drift. KWin accelerates fast ones more than slow ones: a distance of 150 became 270, and a turn did not end where it began. Without acceleration for that device, several fast and slow turns ended at the same place in the virtual machine.
- The left bumper and a stick of a virtual gamepad work in a game as well. The gamepad was there before the game started.
- Not tried in a game yet: the middle mouse button, and movements of the mouse since they no longer drift. In the virtual machine, both arrive as they should.

Each step of a function is a press and a release. A wheel needs a button that stays down as long as the finger, which odial has not had so far.

**Non-Goals:** Windows, multiplayer games, a gamepad for anything but the wheel, and knowing which entry is where. The first can follow as a change of its own. Neither are wheels that open with one press and stay open.

## Name

The first trials were with the weapon wheels of games, but the same menus are for items and buildings in games, and for commands in Blender, Houdini and Maya. "Radial menu" is the name that Steam, Houdini and several games use; "pie menu" means the same. So people read that. The setting is `wheel`, which is short and not about weapons, and in these documents "wheel" means the same.

## Decisions

### 1. A kind of function

```toml
[[app]]
match = ["steam_app_123"]
show = false

[[app.function]]
title = "Weapons"
wheel = { hold = "KEY_TAB", aim = "cursor", reach = 150 }
```

`hold` is a name as in `keys`, or a button of a gamepad, such as `BTN_TL` for the left bumper. All buttons of the gamepad can be used, also the triggers and the directional pad, which are axes there. `aim` is `cursor`, `mouse`, `right-stick` or `left-stick`. Left out, it is `right-stick` for a button of a gamepad, and otherwise `cursor`. `reach` is the distance from the middle in the units of the desktop, 150 by default. A stick is always pushed all the way, so it has none.

Every button goes with every way to point. Games mostly expect both from the same device, but which ones they accept is for the user to find out.

As the only function of an app, the wheel is there as soon as the finger touches the ring. In a menu, it is opened like every other function. So nothing new is needed for choosing between the wheel and other functions, and the centre keeps its meaning: back or close, and the settings when held.

Not chosen: a setting of the app beside its functions, because it would need rules of its own for the menu; and an action, because actions have no end.

### 2. What the dial decides

`Dial` stays pure. While a wheel is the active function, a touch of the ring gives `Effect::Wheel` with one of three things: open, point in a direction, close. Close is a release, like `HoldPointer(false)`: it also happens if the user has left, the dial is switched off, the functions change, or odial ends. If odial is killed, the kernel removes its devices, and with them the button. A reload that needs other devices also closes the wheel, before the device goes that holds the button.

Pointing begins 150 ms after the touch, by a deadline of `Dial`. Before that, the wheel is not open yet, and the movement would turn the view. So a short touch only taps the button, which in many games takes the last weapon.

Over the centre, the last direction stays, because there is none so close to the middle. A second finger ends the touch. The game then picks the entry as well: there is no common way to close a wheel without that.

### 3. Held keys

While the wheel is open, functions for Shift, Ctrl and Alt are not used. The button of the wheel can be one of these keys, and KWin does not tell who holds it.

### 4. Cursor: a second device

The cursor comes from a device with absolute axes, like that of a virtual machine. It is separate from the one for keys, because a device with both kinds of axes may not be taken for a mouse. One open `/dev/uinput` makes one device, so odial opens it twice while it has its group. The second device exists only if the configuration has a wheel with the cursor, so for everyone else nothing changes.

KWin spreads such a device over all screens together. The KWin script therefore also reports where the active window is and how large all screens are together, and odial calculates the place. The middle of the window is right for a game in full screen and in a window, and on each screen. In the virtual machine with two screens, the cursor was exactly where it should be on both, also in full screen. The test program only knew one screen.

### 5. Mouse: the device that is there

The device for keys already has the axes of a mouse, which it never uses. odial switches acceleration off for it over D-Bus, as it switches the touchpad off for holding the pointer. KWin keeps such settings by device, and nothing else of odial uses the pointer. It is switched off again each time the device is made or the configuration changes, so nothing depends on what KWin keeps. If that fails, the wheel works with drift, and the log says so.

The movement to a new direction is divided into steps every 8 ms, so that a game does not miss it. They are at most 12 units long, or a tenth of `reach` if that is more, so the mouse arrives within a tenth of a second from the middle, and within two tenths from the other side. A lift before that ends the movement. If a step is late by half a second, odial was stopped, and the mouse waits for the next direction: somebody else may be at the screen.

Apps that open their menu at the cursor leave it where the entry was picked, up to `reach` away. With `back = true`, odial moves it back by what it has really moved, after the same 60 ms as a stick, so that the app has seen the release at the right place. It does not ask again in that time whether the user is at the screen: as soon as odial learns that they have left, the movement is dropped, and also if it is late by half a second, as with the steps. That is off by default and only for `mouse`: games that hide the cursor would turn the view, and a menu in the middle of the window has no use for it. At the edge of the screen, KWin stops the cursor but odial does not know, so it then comes back too far. Asking KWin for the place each time would need another script, and the menu itself is cut off there as well.

### 6. Gamepad: a third device

It has the numbers, buttons and axes of an Xbox 360 controller, because games know the places of its buttons. As with the cursor, it has an open `/dev/uinput` of its own, and exists only if the configuration has a wheel that needs it.

Then it is there all the time and not only while the game is active: many games look for gamepads when they start, and stop with a message when one disappears. So other games see it, too. Whoever does not want that uses a key and the cursor.

The game has to see the direction at the moment when the button is released. So the stick goes back to its middle 60 ms after the button. A new touch in that time puts it back at once.

### 7. No picture

A dial in the middle of the screen would cover the wheel of the game. So a touch of the ring with a wheel does not bring the dial to the screen, and takes it away if it is there.

### 8. Settings window

The page for a function asks when it is used: turning the ring, or pressing the centre. "Radial menu" is the third choice. Nobody looks for it below "Own function", which is at the end of a long list, so it is also the first entry of that list and leads to the same page. It is not a ready-made function, because nobody knows the button yet. Then the page has, instead of the actions:

- **Opens with:** a key that is recorded like a shortcut, or a button from a list. Buttons of the mouse are needed for using the window, and a gamepad is often not connected, so these are not recorded. Gamepad buttons have the names on an Xbox controller, such as "LB", and say so.
- **Points with:** cursor, mouse, right stick or left stick, each with a few words about when it fits. With a button of a gamepad, the right stick is chosen first.
- **Distance:** only for the cursor and the mouse.

No button is chosen at first, because no one fits most games. The dial uses a change on this page at once, as others, so the player can try the wheel in the game before saving.

Recording takes exactly one key. Ctrl, Shift and Alt count here, because some games open the wheel with them: releasing one without another key records it.

### 9. Windows

The file is the same on both systems, so it is accepted there. The log says that the function does nothing, as for keys that Windows does not have. The settings window does not offer the choice there, but keeps and names a wheel from the file.

### 10. Older versions

0.4 and later skip what they do not know, so they leave the function out. This version does not change an existing setting.

## Risks

- Games differ in how they take the cursor. `aim` and `reach` cover what is known so far. More settings, such as the time until pointing begins, are only added when a game needs them.
- In games with protection against cheating, simulated input can lead to a ban. The README says that the wheel is for single-player games.
- Apps such as Blender and Houdini open the menu at the cursor, so only `mouse` fits there.
- Menus that open with a click and pick with another one, such as the palette of Krita, do not work.
- A game may take the virtual gamepad for that of the first player, or show signs for a gamepad instead of keys while the wheel is used.
- KWin may treat a cursor from an absolute device differently while a game holds the pointer. Such games need `mouse`.
