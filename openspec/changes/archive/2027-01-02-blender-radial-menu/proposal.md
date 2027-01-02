# Proposal

## Why

Blender has round menus of its own, and odial can point in such menus since `radial-menu` and `radial-menu-on-windows`. But whoever adds Blender in the settings gets a ready-made menu without one, and has to find out the key and the right way to point. The owner wants it to be there from the start.

## What Changes

- The ready-made menu for Blender gets a sixth function, **View**, at its end. It opens Blender's View menu with the key `` ` `` and points with the mouse: left, right, top, bottom, front, back, the camera, or what is selected. The cursor goes back to where it was.
- While View is used, the dial is not on the screen, because Blender shows itself what is chosen.
- On Windows, it also works close to the edges of Blender's window, where Blender moves its menu. On Linux, odial does not know where the cursor is, so the wrong entry can be taken there.
- Whoever has added Blender before keeps their menu. **Reset to default** brings the new one, but also takes their own changes to that menu away.

Of all programs with a ready-made menu, only Blender has a round one that is used by holding a key, as far as was found.

Different from the Python driver on purpose: it has no menus for single programs and no radial menus.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: radial menus in the ready-made menus, and the one for Blender.
- `radial-menu`: pointing in Blender at the edge of its window.

## Impact

`settings/src/layouts.rs`, one icon in `display/icons` with its name in `display/src/windows/icons.rs`, `src/windows/wheel.rs` and `src/windows/window.rs`, a test with a real Blender, README.md, AGENTS.md, docs/features.md and docs/windows-trials.md. No new setting, no new crates.
