"""Uses the installed odial as a person would, and looks at what comes of it.

The tests run in this order in one machine, and the dial stays on from one to the next.
"""

import math
import sys
import time
import traceback

from desktop import HERE, Keys, Session, install, run, until
from hid import Keyboard, Mouse, Touchpad
from screen import pixel

F13, F14, F15 = 183, 184, 185
VOLUMEDOWN, VOLUMEUP = 114, 115
HIDE_AFTER = 3


def functions(table, *keys):
    return "".join(
        f'[[{table}.function]]\ntitle = "{key}"\nthreshold = 30\nclockwise = {{ keys = ["KEY_{key}"] }}\n'
        for key in keys)


SETTINGS = f"[settings]\nhide_after = {HIDE_AFTER}\n"
APP = '[[app]]\nmatch = ["kdialog"]\n' + functions("app", "F14")
CONFIG = SETTINGS + functions("default", "F13") + APP
STAYING = CONFIG.replace(SETTINGS, "[settings]\nhide_after = 0\n")

# Inside of the centre of the dial but beside its text, and in its ring at the top, above the other windows.
CENTRE = (640, 445)
EDGE = (640, 305)
CLASSIC = (0x21, 0x25, 0x35)

# After its rules, like at the start of a computer.
install()
pad = Touchpad()
mouse = Mouse()
keyboard = Keyboard()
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


def hold_centre():
    # The kernel lifts a finger that is not reported for a tenth of a second.
    pad.stroke([(586, 573)] * 65, seconds=1.3)


def expect(what, expected, actual):
    assert expected == actual, f"{what}: expected {expected}, got {actual}"


def turning_sends(*codes):
    keys.listen(codes[0])
    turn()
    expect("keys", list(codes), keys.pressed())


def reads():
    """How often odial has read the configuration again."""
    return first.log("odial").count("as it is now")


def names(session=first):
    return [window["name"] for window in session.windows()]


def is_shown():
    return "odial-display" in names()


def is_green(colour):
    """More than anything else, as in the style Dusk."""
    return max(colour) == colour[1] != colour[2]


def active():
    return next((window["name"] for window in first.windows() if window["active"]), None)


def place_in_settings(x, y):
    """On the screen, for a distance from the top left corner of the window or, if it is negative, from the other side."""
    window = next(window for window in first.windows() if window["name"] == "odial-settings")
    width, height = window["screen"]
    x += window["width"] if x < 0 else 0
    y += window["height"] if y < 0 else 0
    return window["x"] + x, window["y"] + y, width, height


def click_in_settings(x, y):
    x, y, width, height = place_in_settings(x, y)
    mouse.click(x / width, y / height)
    time.sleep(0.3)


def the_dialog_keeps_its_colour():
    """Each time something in it changes, only that part of the window is drawn again."""
    beside_the_buttons = place_in_settings(260, 392)[:2]
    before = pixel(*beside_the_buttons)
    for x in (481, 577) * 3:
        x, y, width, height = place_in_settings(x, 392)
        mouse.move(x / width, y / height)
        time.sleep(0.2)
    expect("the colour of the dialog", before, pixel(*beside_the_buttons))


# Tests


def one_open_uinput_makes_several_devices():
    run(str(HERE.parent / "uinput_reuse"))


def a_swipe_switches_the_dial_and_its_light():
    first.configure(CONFIG)
    first.choose_colours()
    first.start()
    swipe()
    until("the light is on", lambda: pad.light)
    until("the dial is on the screen before it is touched", is_shown)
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
    first.configure(CONFIG.replace(f"hide_after = {HIDE_AFTER}", "hide_after = -1"))
    first.reload()
    until("the log names the mistake", lambda: "`hide_after`" in first.log("odial"))
    turning_sends(F15, F15, F15)
    first.configure(CONFIG)
    first.reload()
    until("the correct file is used", lambda: reads() == 2)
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


def the_dial_has_the_menu_that_is_chosen_in_the_settings():
    # Nothing has been clicked in it yet, but it was opened on the menu of the program.
    first.activate_none()
    turning_sends(F13, F13, F13)
    first.activate("odial-settings")
    turning_sends(F14, F14, F14)
    click_in_settings(50, 112)  # All other apps
    turning_sends(F13, F13, F13)
    first.activate("org.kde.kdialog")
    turning_sends(F14, F14, F14)
    first.activate("odial-settings")
    turning_sends(F13, F13, F13)
    click_in_settings(50, 147)  # the program in the list
    turning_sends(F14, F14, F14)


def a_change_is_tried_before_it_is_saved_and_ends_with_the_window():
    click_in_settings(-85, 124)  # Remove app
    first.activate("org.kde.kdialog")
    turning_sends(F13, F13, F13)
    expect("the file", CONFIG, first.config.read_text())
    # As if it had crashed.
    run("pkill", "--exact", "odial-settings")
    until("the settings have ended", lambda: "odial-settings" not in names())
    turning_sends(F14, F14, F14)


def a_click_on_the_dial_brings_the_settings_back():
    mouse.click(0.5, 0.5)
    until("the settings are active", lambda: active() == "odial-settings")
    process = run("pgrep", "--exact", "odial-settings")
    click_in_settings(50, 112)  # All other apps
    turning_sends(F13, F13, F13)
    # Beside the dial, which would be covered. They are active already, so they stay as they are.
    first.move("odial-settings", -700)
    expect("the active window", "odial-settings", active())
    mouse.click(0.5, 0.5)
    time.sleep(2)
    turning_sends(F13, F13, F13)
    first.move("odial-settings", 700)
    first.minimise("odial-settings")
    until("another window is active", lambda: active() != "odial-settings")
    first.activate("org.kde.kdialog")
    turn()  # The dial does not stay for ever now.
    until("the dial is above the settings", lambda: order() == ["settings", "dial"])
    mouse.click(0.5, 0.5)
    until("the settings are active again", lambda: active() == "odial-settings")
    turning_sends(F14, F14, F14)  # the menu of the program again
    until("it is the same window", lambda: run("pgrep", "--exact", "odial-settings") == process)


def the_dial_goes_while_the_settings_are_minimised():
    first.minimise("odial-settings")
    until("the dial has left the screen", lambda: not is_shown(), HIDE_AFTER + 5)
    expect("the light", True, pad.light)
    first.minimise("odial-settings", False)
    the_dial_comes_and_stays()
    # As long as one of two windows is not minimised, the dial stays.
    first.minimise("odial-settings")
    first.start_program("settings", "odial-settings")
    until("both settings are open", lambda: names().count("odial-settings") == 2)
    the_dial_comes_and_stays()
    first.systemctl("stop", "settings")
    until("the dial has left the screen", lambda: not is_shown(), HIDE_AFTER + 5)
    # A new window has nothing to do with one that ended while it was minimised.
    run("pkill", "--exact", "odial-settings")
    until("the settings have ended", lambda: "odial-settings" not in names())
    first.activate("org.kde.kdialog")
    turn()
    until("the dial is on the screen again", is_shown)
    mouse.click(0.5, 0.5)
    until("the settings are active", lambda: active() == "odial-settings")
    the_dial_comes_and_stays()


def the_dial_comes_and_stays():
    turn()
    until("the dial is on the screen", is_shown)
    time.sleep(HIDE_AFTER + 2)
    expect("the dial is still on the screen", True, is_shown())


def saving_in_the_settings_leaves_the_dial_on():
    """Without a menu of its own, the program gets the normal one. The window was opened on it."""
    before = first.process("odial"), first.process("odial-display")
    lights = pad.switched
    click_in_settings(-85, 124)  # Remove app
    click_in_settings(-42, -28)  # Save
    until("the file is saved", lambda: "kdialog" not in first.config.read_text())
    until("odial has read it", lambda: reads() == 3)
    turning_sends(F13, F13, F13)
    expect("the processes", before, (first.process("odial"), first.process("odial-display")))
    expect("how often the light was switched", lights, pad.switched)


def the_picture_can_be_switched_off_and_on_again():
    lights = pad.switched
    click_in_settings(147, 60)  # Dial on the screen
    click_in_settings(40, 188)  # Show the dial on the screen
    until("the dial has left the screen", lambda: not is_shown())
    until("odial has read it", lambda: reads() == 4)
    turning_sends(F13, F13, F13)
    expect("the dial is on the screen", False, is_shown())
    click_in_settings(40, 188)
    until("odial has read it again", lambda: reads() == 5)
    turning_sends(F13, F13, F13)
    until("the dial is on the screen again", is_shown)
    expect("how often the light was switched", lights, pad.switched)


def another_style_applies_to_the_dial_on_the_screen():
    first.activate("org.kde.kdialog")
    until("the dial has its usual colour", lambda: pixel(*CENTRE) == CLASSIC)
    first.activate("odial-settings")
    click_in_settings(127, 300)  # Dusk
    until("the file is saved", lambda: 'style = "dusk"' in first.config.read_text())
    first.activate("org.kde.kdialog")
    until("the dial is above the settings", lambda: order() == ["settings", "dial"])
    until("the dial has the new colour", lambda: is_green(pixel(*CENTRE)))


def closing_asks_and_takes_the_keys_for_it():
    before = first.config.read_text()
    first.activate("odial-settings")
    click_in_settings(40, 60)  # Apps
    click_in_settings(50, 112)  # All other apps
    click_in_settings(320, 250)  # Add function
    click_in_settings(400, 170)  # the first one in the list
    for _ in range(2):
        first.close("odial-settings")
        time.sleep(1)
        expect("the settings are open", True, "odial-settings" in names())
        keyboard.press(Keyboard.ESCAPE)
        time.sleep(0.5)
    expect("the file", before, first.config.read_text())
    first.close("odial-settings")
    time.sleep(1)
    keyboard.press(Keyboard.ENTER)
    until("the file is saved", lambda: first.config.read_text() != before)
    until("the settings have closed", lambda: "odial-settings" not in names())
    until("odial has read it", lambda: reads() == 7)


def the_dial_goes_after_the_settings_have_closed():
    until("the settings have closed", lambda: "odial-settings" not in names())
    until("the dial has left the screen", lambda: not is_shown(), HIDE_AFTER + 5)
    expect("the light", True, pad.light)


def the_settings_ask_to_add_the_program_used_last():
    """It is not in the search, because it has no entry in the program menu."""
    first.activate("org.kde.kdialog")
    turn()
    until("the dial is on the screen", is_shown)
    mouse.click(0.5, 0.5)
    until("the settings are active", lambda: active() == "odial-settings")
    time.sleep(1)
    the_dialog_keeps_its_colour()
    keyboard.press(Keyboard.ESCAPE)
    time.sleep(0.5)
    keyboard.press(Keyboard.ENTER)  # There is no question any more.
    first.close("odial-settings")
    until("the settings have closed, so nothing was added", lambda: "odial-settings" not in names())
    first.activate("org.kde.kdialog")
    hold_centre()
    until("the settings are active again", lambda: active() == "odial-settings")
    time.sleep(1)
    keyboard.press(Keyboard.ENTER)  # Add, with the title of its window as the name
    time.sleep(0.5)
    click_in_settings(320, 243)  # Add function
    click_in_settings(400, 170)  # the first one in the list
    click_in_settings(-42, -28)  # Save
    until("the file has the program", lambda: 'match = ["org.kde.kdialog"]' in first.config.read_text())
    name = next(line for line in first.config.read_text().splitlines() if line.startswith("name = "))
    assert len(name) > len('name = ""'), name
    until("odial has read it", lambda: reads() == 8)
    first.close("odial-settings")
    until("the settings have closed", lambda: "odial-settings" not in names())
    until("the dial has left the screen", lambda: not is_shown(), HIDE_AFTER + 5)


def holding_the_centre_opens_the_settings_above_a_full_screen():
    first.activate("org.kde.kdialog")
    first.fill_screen("org.kde.kdialog", True)
    turn()
    until("the dial is above the program", lambda: names()[-1] == "odial-display")
    hold_centre()
    until("the settings are active", lambda: active() == "odial-settings")
    until("the settings are above the program and the dial", lambda: names()[-1] == "odial-settings")
    process = run("pgrep", "--exact", "odial-settings")
    first.activate("org.kde.kdialog")
    until("the dial is above the program again", lambda: names()[-1] == "odial-display")
    hold_centre()
    until("the same settings are active again", lambda: active() == "odial-settings")
    until("only that window is left", lambda: run("pgrep", "--exact", "odial-settings") == process)
    first.close("odial-settings")
    until("the settings have closed", lambda: "odial-settings" not in names())


def holding_the_centre_opens_the_settings_without_the_picture():
    text = first.config.read_text()
    first.configure(text.replace("name = ", "show = false\nname = "))
    first.reload()
    until("odial has read it", lambda: reads() == 9)
    first.activate("org.kde.kdialog")
    until("the dial has left the screen", lambda: not is_shown())
    hold_centre()
    until("the settings are active", lambda: active() == "odial-settings")
    first.close("odial-settings")
    until("the settings have closed", lambda: "odial-settings" not in names())
    first.fill_screen("org.kde.kdialog", False)


def a_program_can_do_without_the_picture():
    first.activate("org.kde.kdialog")
    first.configure(CONFIG.replace("[[app]]\n", "[[app]]\nshow = false\n"))
    first.reload()
    until("odial has read it", lambda: reads() == 10)
    turning_sends(F14, F14, F14)
    expect("the dial is on the screen", False, is_shown())
    first.activate_none()
    turning_sends(F13, F13, F13)
    until("the dial is on the screen for others", is_shown)
    first.activate("org.kde.kdialog")
    until("the dial has left the screen", lambda: not is_shown(), 2)


def a_dial_can_stay():
    first.configure(STAYING)
    first.reload()
    until("odial has read it", lambda: reads() == 11)
    turn()
    until("the dial is on the screen", is_shown)
    time.sleep(HIDE_AFTER + 2)
    expect("the dial is still on the screen", True, is_shown())


def a_smaller_dial_leaves_the_clicks_beside_it_alone():
    expect("the colour of the dial", CLASSIC, pixel(*CENTRE))
    behind = pixel(10, 10)
    assert pixel(*EDGE) != behind, "the dial is not where it should be"
    first.configure(STAYING + '[display]\nsize = "compact"\n')
    first.reload()
    until("the dial is smaller", lambda: pixel(*EDGE) == behind)
    expect("the colour of the dial", CLASSIC, pixel(*CENTRE))
    mouse.click(EDGE[0] / 1280, EDGE[1] / 800)
    time.sleep(2)
    expect("the settings are open", False, "odial-settings" in names())
    first.configure(CONFIG)
    first.reload()
    until("odial has read it again", lambda: reads() == 13)


def a_held_key_uses_its_function_at_once():
    """That of the menu for all others, because the program has no function for it."""
    before = reads()
    first.configure(SETTINGS + functions("default", "F13", "F15") + 'modifier = "shift"\n' + APP)
    first.reload()
    until("odial has read it", lambda: reads() == before + 1)
    first.activate("org.kde.kdialog")
    turning_sends(F14, F14, F14)
    keyboard.hold(Keyboard.LEFT_SHIFT)
    expect("KWin does not tell about held keys", False, "which keys are held" in first.log("odial"))
    turning_sends(F15, F15, F15)
    keyboard.hold(0)
    turning_sends(F14, F14, F14)

    # The key alone shows nothing, and the dial only stays as long as it is held.
    until("the dial has left the screen", lambda: not is_shown(), HIDE_AFTER + 5)
    keyboard.hold(Keyboard.LEFT_SHIFT)
    expect("the dial is on the screen", False, is_shown())
    turn()
    until("the dial is on the screen", is_shown)
    keyboard.hold(0)
    until("the dial has left the screen at once", lambda: not is_shown(), 1)

    # In a menu, turning selects something and sends no key.
    first.activate_none()
    keyboard.hold(Keyboard.LEFT_SHIFT)
    turning_sends(F15, F15, F15)
    keyboard.hold(0)
    turn()
    expect("keys", [], keys.pressed())
    first.configure(CONFIG)
    first.reload()
    until("the old file is used", lambda: reads() == before + 2)
    first.activate("org.kde.kdialog")


def media_keys_work_while_a_key_is_held():
    """KWin has nothing for Ctrl and Volume Up, so pressing the key would do nothing."""
    before = reads()
    first.add_shortcut("odial-test-louder", "Volume Up")
    first.add_shortcut("odial-test-finer", "Shift+Volume Up")
    louder = functions("default", "VOLUMEUP") + 'modifier = "ctrl"\n'
    first.configure(SETTINGS + louder)
    first.reload()
    until("odial has read it", lambda: reads() == before + 1)
    keys.listen(VOLUMEUP)
    for held, name, count in [
        (Keyboard.LEFT_CTRL, "odial-test-louder", 3),
        (Keyboard.LEFT_ALT, "odial-test-louder", 6),
        (Keyboard.LEFT_SHIFT, "odial-test-finer", 3),
    ]:
        keyboard.hold(held)
        turn()
        until(f"{name} is carried out", lambda: first.carried_out(name) == count, 5)
        expect("keys", [], keys.pressed())
        keyboard.hold(0)

    # Without a held key, KWin gets the key itself.
    turning_sends(VOLUMEUP, VOLUMEUP, VOLUMEUP)
    until("the shortcut is carried out", lambda: first.carried_out("odial-test-louder") == 9, 5)

    # Nothing in KWin belongs to this key.
    first.configure(SETTINGS + louder.replace("VOLUMEUP", "VOLUMEDOWN"))
    first.reload()
    until("odial has read it again", lambda: reads() == before + 2)
    keys.listen(VOLUMEDOWN)
    keyboard.hold(Keyboard.LEFT_CTRL)
    turning_sends(VOLUMEDOWN, VOLUMEDOWN, VOLUMEDOWN)
    keyboard.hold(0)
    first.configure(CONFIG)
    first.reload()
    until("the old file is used", lambda: reads() == before + 3)


def a_file_of_a_later_version_works_without_what_is_new():
    """Such as after going back to this version."""
    later = CONFIG.replace("F14", "F15") + '\n[display]\nstyle = "neon"\nopacity = 0.5\n'
    before = reads()
    line = later.splitlines().index("opacity = 0.5") + 1
    first.configure(later)
    first.reload()
    until("the file is used", lambda: reads() == before + 1)
    turning_sends(F15, F15, F15)
    for program in ("odial", "odial-display"):
        expect(f"{program} names the setting", True, f"line {line}: `opacity`" in first.log(program))
    first.configure(CONFIG)
    first.reload()
    until("the old file is used", lambda: reads() == before + 2)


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
    the_dial_has_the_menu_that_is_chosen_in_the_settings,
    a_change_is_tried_before_it_is_saved_and_ends_with_the_window,
    a_click_on_the_dial_brings_the_settings_back,
    the_dial_goes_while_the_settings_are_minimised,
    saving_in_the_settings_leaves_the_dial_on,
    the_picture_can_be_switched_off_and_on_again,
    another_style_applies_to_the_dial_on_the_screen,
    closing_asks_and_takes_the_keys_for_it,
    the_dial_goes_after_the_settings_have_closed,
    the_settings_ask_to_add_the_program_used_last,
    holding_the_centre_opens_the_settings_above_a_full_screen,
    holding_the_centre_opens_the_settings_without_the_picture,
    a_program_can_do_without_the_picture,
    a_dial_can_stay,
    a_smaller_dial_leaves_the_clicks_beside_it_alone,
    a_held_key_uses_its_function_at_once,
    media_keys_work_while_a_key_is_held,
    a_file_of_a_later_version_works_without_what_is_new,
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
