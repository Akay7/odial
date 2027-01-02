"""Uses the View menu of a real Blender with the key and the movements that odial would send.

blender --factory-startup --enable-event-simulate --python view.py -- FOLDER

It writes the width, height and scale of its window to FOLDER/window. Each line of FOLDER/events is
one use of the menu: where the cursor is, and then what odial sends. The entries that were taken
come to FOLDER/picked, one in each line. Nothing of this needs the real mouse or keys.
"""

import sys
import traceback
from pathlib import Path

import bpy
from mathutils import Quaternion, Vector

FOLDER = Path(sys.argv[sys.argv.index("--") + 1])
# Where each entry looks.
WAYS = {
    "Left": (1, 0, 0), "Right": (-1, 0, 0), "Front": (0, 1, 0), "Back": (0, -1, 0),
    "Top": (0, 0, -1), "Bottom": (0, 0, 1),
}
PLACE = Vector((3, 4, 5))


def write(name, text):
    """The whole file at once: the test waits for it."""
    unfinished = FOLDER / "unfinished"
    unfinished.write_text(text)
    unfinished.replace(FOLDER / name)


def view(window):
    area = next(area for area in window.screen.areas if area.type == "VIEW_3D")
    return area, area.spaces[0].region_3d


def reset(window):
    """To a view that no entry has."""
    region = view(window)[1]
    region.view_perspective = "PERSP"
    region.view_rotation = Quaternion((0.8, 0.3, 0.2, 0.4)).normalized()
    region.view_location = PLACE
    region.view_distance = 33


def picked(window):
    region = view(window)[1]
    if region.view_perspective == "CAMERA":
        return "View Camera"
    way = region.view_rotation @ Vector((0, 0, -1))
    for name, other in WAYS.items():
        if (way - Vector(other)).length < 0.001:
            return name
    return "View Selected" if (region.view_location - PLACE).length > 0.001 else "nothing"


def use(window, line):
    """Waits for as long as odial does in between."""
    start, *events = line.split(";")
    x, y = 0, 0

    def send(kind, value):
        # Blender counts from below.
        window.event_simulate(kind, value, x=x, y=window.height - 1 - y)

    def move(place):
        nonlocal x, y
        x, y = map(int, place.split(","))
        send("MOUSEMOVE", "NOTHING")

    move(start)
    # A menu that is still open.
    send("ESC", "PRESS")
    send("ESC", "RELEASE")
    yield 0.02
    reset(window)
    yield 0.02
    for event in events:
        if event.startswith("at "):
            move(event.removeprefix("at "))
            yield 0.008
        elif event.startswith("+"):
            send("ACCENT_GRAVE", "PRESS")
            yield 0.15
        else:
            send("ACCENT_GRAVE", "RELEASE")
            yield 0.06
    return picked(window)


def run():
    preferences = bpy.context.preferences
    preferences.view.show_splash = False
    preferences.view.smooth_view = 0
    yield 0.5
    window = bpy.context.window_manager.windows[0]
    with bpy.context.temp_override(window=window, area=view(window)[0]):
        bpy.ops.screen.screen_full_area(use_hide_panels=True)
    yield 0.3
    write("window", f"{window.width} {window.height} {preferences.system.ui_scale}")
    while not (FOLDER / "events").exists():
        yield 0.05
    entries = []
    for line in (FOLDER / "events").read_text().splitlines():
        entries.append((yield from use(window, line)))
    write("picked", "\n".join(entries))


steps = run()


def step():
    try:
        return next(steps)
    except StopIteration:
        pass
    except Exception:
        # The test shows one or the other, depending on how far this came.
        traceback.print_exc()
        write("picked", traceback.format_exc())
    bpy.app.use_event_simulate = False
    bpy.ops.wm.quit_blender()


bpy.app.timers.register(step, first_interval=0.5)
