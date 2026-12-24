"""Uses the installed odial as a person would, and looks at what comes of it.

The tests run in this order in one machine, and the dial stays on from one to the next.
"""

import math
import sys
import time
import traceback

from desktop import HERE, Keys, Session, install, run, until
from hid import Mouse, Touchpad

F13, F14, F15 = 183, 184, 185
HIDE_AFTER = 3


def functions(table, *keys):
    return "".join(
        f'[[{table}.function]]\ntitle = "{key}"\nthreshold = 30\nclockwise = {{ keys = ["KEY_{key}"] }}\n'
        for key in keys)


SETTINGS = f"[settings]\nhide_after = {HIDE_AFTER}\n"
APP = '[[app]]\nmatch = ["kdialog"]\n' + functions("app", "F14")
CONFIG = SETTINGS + functions("default", "F13") + APP

# After its rules, like at the start of a computer.
install()
pad = Touchpad()
mouse = Mouse()
keys = Keys()
first = Session("first", 1)
second = Session("second", 2)


def swipe():
    """From the corner icon towards the centre of the touchpad."""
    pad.stroke([(3900 - step * 70, 100 + step * 45) for step in range(12)])


def turn():
    """A third of a circle clockwise, which is three steps of 30 degrees and a rest."""
    pad.stroke([(586 + 320 * math.sin(math.radians(angle)), 573 - 320 * math.cos(math.radians(angle)))
                for angle in range(0, 105, 3)])


def expect(what, expected, actual):
    assert expected == actual, f"{what}: expected {expected}, got {actual}"


def turning_sends(*codes):
    keys.listen(codes[0])
    turn()
    expect("keys", list(codes), keys.pressed())


def names(session=first):
    return [window["name"] for window in session.windows()]


def is_shown():
    return "odial-display" in names()


def active():
    return next((window["name"] for window in first.windows() if window["active"]), None)


def click_in_settings(x, y):
    """At a distance from the top left corner of the window. A negative one is from the other side."""
    window = next(window for window in first.windows() if window["name"] == "odial-settings")
    width, height = window["screen"]
    x += window["width"] if x < 0 else 0
    y += window["height"] if y < 0 else 0
    mouse.click((window["x"] + x) / width, (window["y"] + y) / height)
    time.sleep(0.3)


# Tests


def one_open_uinput_makes_several_devices():
    run(str(HERE.parent / "uinput_reuse"))


def a_swipe_switches_the_dial_and_its_light():
    first.configure(CONFIG)
    first.start()
    swipe()
    until("the light is on", lambda: pad.light)
    expect("the dial is on the screen before it is touched", False, is_shown())
    turning_sends(F13, F13, F13)
    expect("the dial is on the screen", True, is_shown())
    swipe()
    until("the light is off", lambda: not pad.light)
    until("the dial has left the screen", lambda: not is_shown())
    swipe()
    until("the light is on again", lambda: pad.light)


def a_reload_uses_a_new_key_and_leaves_the_dial_on():
    before = first.process("odial"), first.process("odial-display")
    lights = pad.switched
    first.configure(CONFIG.replace("F13", "F15"))
    first.reload()
    until("odial has read it", lambda: "using the configuration as it is now" in first.log("odial"))
    turning_sends(F15, F15, F15)
    expect("the processes", before, (first.process("odial"), first.process("odial-display")))
    expect("how often the light was switched", lights, pad.switched)


def a_mistake_in_the_file_changes_nothing():
    first.configure(CONFIG + "\n[setings]\n")
    first.reload()
    until("the log names the mistake", lambda: "setings" in first.log("odial"))
    turning_sends(F15, F15, F15)
    first.configure(CONFIG)
    first.reload()
    until("the correct file is used", lambda: first.log("odial").count("as it is now") == 2)
    turning_sends(F13, F13, F13)


def the_dial_stays_with_the_menu_of_the_last_window_while_the_settings_are_open():
    first.start_program("dialog", "kdialog", "--msgbox", "A program with a menu of its own")
    until("the program is active", lambda: active() == "org.kde.kdialog")
    turning_sends(F14, F14, F14)
    mouse.click(0.5, 0.5)
    until("the settings are active", lambda: active() == "odial-settings")
    time.sleep(HIDE_AFTER + 2)
    expect("the dial is on the screen", True, is_shown())
    turning_sends(F14, F14, F14)


def the_active_settings_are_above_the_dial():
    until("the settings are above the dial", lambda: order() == ["dial", "settings"])
    first.activate("org.kde.kdialog")
    until("the dial is above the settings", lambda: order() == ["settings", "dial"])
    first.activate("odial-settings")
    until("the settings are above the dial again", lambda: order() == ["dial", "settings"])


def order():
    short = {"odial-display": "dial", "odial-settings": "settings"}
    return [short[name] for name in names() if name in short]


def saving_in_the_settings_leaves_the_dial_on():
    """Without a menu of its own, the program gets the normal one."""
    before = first.process("odial"), first.process("odial-display")
    lights = pad.switched
    click_in_settings(50, 99)  # the program in the list
    click_in_settings(-85, 76)  # Remove app
    click_in_settings(-42, -28)  # Save
    until("the file is saved", lambda: "kdialog" not in first.config.read_text())
    until("odial has read it", lambda: first.log("odial").count("as it is now") == 3)
    turning_sends(F13, F13, F13)
    expect("the processes", before, (first.process("odial"), first.process("odial-display")))
    expect("how often the light was switched", lights, pad.switched)


def the_dial_goes_after_the_settings_have_closed():
    first.close("odial-settings")
    until("the settings have closed", lambda: "odial-settings" not in names())
    until("the dial has left the screen", lambda: not is_shown(), HIDE_AFTER + 5)
    expect("the light", True, pad.light)


def another_user_at_the_screen_gets_nothing():
    second.start()
    until("the light is off", lambda: not pad.light)
    swipe()
    until("the dial of the second user is on", lambda: pad.light)
    first.show()
    until("the light is off again", lambda: not pad.light)
    second.systemctl("stop", "odial")
    first.systemctl("stop", "odial")
    second.show()
    first.systemctl("start", "odial")
    until("odial of the first user is ready", lambda: first.log("odial").count("ready;") == 2)
    swipe()
    turn()
    time.sleep(1)
    expect("the light", False, pad.light)
    expect("input devices of odial", False, keys.exist())


TESTS = [
    one_open_uinput_makes_several_devices,
    a_swipe_switches_the_dial_and_its_light,
    a_reload_uses_a_new_key_and_leaves_the_dial_on,
    a_mistake_in_the_file_changes_nothing,
    the_dial_stays_with_the_menu_of_the_last_window_while_the_settings_are_open,
    the_active_settings_are_above_the_dial,
    saving_in_the_settings_leaves_the_dial_on,
    the_dial_goes_after_the_settings_have_closed,
    another_user_at_the_screen_gets_nothing,
]


def picture(name):
    """`run.sh` sees this line and takes one."""
    print(f"PICTURE {name}")
    time.sleep(1.5)


for test in TESTS:
    start = time.monotonic()
    try:
        test()
    except Exception:
        print(f"FAILED: {test.__name__}")
        traceback.print_exc(file=sys.stdout)
        picture(test.__name__)
        # The next ones build on this one.
        sys.exit(1)
    print(f"ok: {test.__name__} ({time.monotonic() - start:.1f} s)")
