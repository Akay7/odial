# Proposal

## Why

Blender has round menus of its own, and odial can point in such menus since `radial-menu` and `radial-menu-on-windows`. But whoever adds Blender in the settings gets a ready-made menu without one, and has to find out the key and the right way to point. The owner wants it to be there from the start.

## What Changes

- The ready-made menu for Blender gets a sixth function, **View**, at its end. It opens Blender's View menu with the key `` ` `` and points with the mouse: left, right, top, bottom, front, back, the camera, or what is selected. The cursor goes back to where it was.
- While View is used, the dial is not on the screen, because Blender shows itself what is chosen.
- Whoever has added Blender before keeps their menu. **Reset to default** brings the new one, but also takes their own changes to that menu away.

All programs with a ready-made menu were searched. Only for Blender, a round menu was found that is used by holding a key, see the design.

Different from the Python driver on purpose: it has no menus for single programs and no radial menus.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: radial menus in the ready-made menus, and the one for Blender.

## Impact

`settings/src/layouts.rs`, one icon in `display/icons` with its name in `display/src/windows/icons.rs`, README.md, docs/features.md and docs/windows-trials.md. No change to `odial` itself, no new setting, no new crates.
