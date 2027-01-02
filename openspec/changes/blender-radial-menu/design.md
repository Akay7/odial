# Design

## Context

`layouts::for_program` has the ready-made menus. So far, each of their functions is for turning and sends a shortcut. `Function` in the settings already has `wheel` and `show`, so a layout can have a radial menu without anything new in `odial` or in the file.

What was found out, in the sources of the programs:

| Question | Answer |
|---|---|
| Which key opens Blender's View menu? | `ACCENT_GRAVE` alone, in `blender_default.py` of 4.2, 4.5, 5.0, 5.1 and the current one. In the 3D view and, with other entries, in most other editors |
| What is in it? | The six sides, "View Camera" and "View Selected" (`VIEW3D_MT_view_pie` of 5.1) |
| Does it take the entry when the key is released? | Yes, if the key was held for longer than the "Tap Timeout" of the preferences, or the mouse has moved before. After a shorter tap it stays open and waits for a click (`pie_handler`) |
| And with "Pie Menu on Drag" in the preferences? | Then the menu opens when the mouse moves with the key down, which odial does too. A tap does something else |
| Do the others with a ready-made menu have one? | None was found, see below |

The others were searched on 2 January 2027 for pie, radial, circular and marking menus, and the like. A menu that its makers call something else could have been missed.

| Program | Result |
|---|---|
| Krita | A round palette with brushes and colours. In 5.2.9 and 6.0.5, it only opens when the right button is released (`KisPopupWidgetAction::end`), stays open, and takes a click with the left one. So a radial menu of odial cannot pick in it. Pie menus come with the plugin Shortcut Composer, which has no keys by default |
| FreeCAD | Only a comment about pie menus that users make |
| GIMP, Inkscape, Kdenlive, Shotcut, Audacity, MuseScore, VLC, mpv, Okular, Visual Studio Code | Nothing in their current source code |
| Firefox, Chrome and Chromium, LibreOffice | Nothing in the code search of GitHub, which did find other parts of them |
| Thunderbird | No file with such a name. What is in the files was not searched |
| Microsoft Edge | Its own parts are not public. Nothing in Chromium, and nothing found on the web |

## Goals / Non-Goals

**Goals:** a radial menu that works in Blender right after adding it, on both systems.

**Non-Goals:** new abilities of radial menus, such as a button together with Shift, or menus that stay open. Adding View to menus that are in the file already.

## Decisions

### 1. View, and only that

It has eight entries around it, which suits the ring, and is useful in every kind of work. Its key is no letter, so the rule for layouts stays as it is: no letter or digit alone, because it would end up in a text if a field is active. A `` ` `` can end up there too, like the brackets of "Brush size", and the README already says to click into the picture first.

Not chosen:

- **Shading (Z):** the example in the README. Its key is a letter, and is elsewhere on a German keyboard. Who wants it can add it.
- **Pivot point (.) and orientation (,):** they would fit the rule, but are for fewer users, and a menu with eight functions is harder to hit.

### 2. At the end

So the functions that somebody knows by their place stay where they are in the circle, as far as a sixth one allows.

### 3. Mouse, with the cursor brought back

Blender opens the menu at the cursor, so `cursor`, which counts from the middle of the window, would point to the wrong entries. Close to the edge of its window, Blender moves the menu inwards but leaves the cursor, see the risks. The distance stays the usual one. The cursor has to go back, so that it is still over the same object and editor.

### 4. Without the dial on the screen

The dial is in the middle of the screen by default, which is where the 3D view usually is. It would cover Blender's menu, and take the clicks if the cursor is below it. `show = false` of the function was made for that in Blender (`show-dial-per-function`), and the menu of the dial is still shown.

### 5. The icon

`view-visible` of Breeze, an eye, which stands for "View" on Linux. On Windows it is `eye` of Fluent UI System Icons, at the commit that `SOURCES.md` names.

## Risks / Trade-offs

- [On Linux, a pie menu in Blender was tried for `radial-menu`, but not on Windows, and nothing says that it was this one] → It has to be tried by hand on Windows before this is finished. If it does not work there, the layout is taken out again, and what is missing becomes a change of its own.
- [Close to an edge of Blender's window, the menu is not around the cursor (`interface_region_popup.cc`), so another entry than the one in the direction of the finger can be taken, or none] → The README says to keep the cursor away from the edges. Blender shows which entry it will take. On Linux, the cursor can also come back too far at the edge of the screen, as the design of `radial-menu` says.
- [A second finger that lands a little later ends the touch. If that was within 0.2 s, Blender takes it for a tap, and its menu stays open] → The README says how to close it, and to leave View with the centre.
- [Blender from the Microsoft Store: what the settings save for it does not fit its window, because Blender gives that an id of its own. So its ready-made menu is not used there] → That is so for all its functions since before this change, and needs a change of its own. Adding Blender while it is in front, and then **Reset to default**, works around it.
- [On other keyboards, the key left of the 1 is another one for Blender, such as ^ on a German one] → The README names View among the functions to check there, and the key can be recorded again.
- [Somebody has changed the key in Blender, or uses its keymap "Industry Compatible"] → As with all layouts, which only know the defaults.
- [On Linux without KDE Plasma, radial menus do not work, so View does nothing] → As for every radial menu. The README says so.
