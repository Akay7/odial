"""Tries odial on Windows with the virtual touchpad: python tests.py ODIAL.EXE FOLDER

Each test starts an odial of its own, and all of them run, also if one has failed. Logs and
pictures of the failed ones are in FOLDER.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import time
import traceback
from pathlib import Path

import desktop
from desktop import bring_to_front, find, pointer, put_pointer, wait_until
from touchpad import BESIDE, CENTRE, Touchpad, ring

HERE = Path(__file__).parent
PROGRAM, RESULTS = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
try:
    pad = Touchpad()
except FileNotFoundError:
    sys.exit("There is no virtual touchpad, so nothing was tested.")


def expect(what, expected, actual):
    assert expected == actual, f"{what}: expected {expected}, got {actual}"


def keep_picture():
    """Of the first moment when something is wrong, before the windows are closed."""
    file = RESULTS / f"{current}.png"
    if not file.exists():
        desktop.take_picture(file)


class Odial:
    """Runs until the end of `with`. `apps` are what the entries `[[app]]` look for, by name."""

    def __init__(self, test, apps=None):
        self.folder = RESULTS / test
        (self.folder / "odial").mkdir(parents=True)
        self.turned = self.folder / "turned.txt"
        entries = [("[[default.function]]", "other")]
        for name, match in (apps or {}).items():
            entries.append((f"[[app]]\n{match}\n[[app.function]]", name))
        (self.folder / "odial" / "config.toml").write_text("\n".join(f"""
{head}
title = "{name}"
threshold = 30
clockwise = {{ command = 'echo {name}+>>"{self.turned}"' }}
counterclockwise = {{ command = 'echo {name}->>"{self.turned}"' }}
""" for head, name in entries))

    def __enter__(self):
        names = ("APPDATA", "LOCALAPPDATA", "TMP", "TEMP")
        environment = os.environ | dict.fromkeys(names, str(self.folder)) | {
            "ODIAL_PIPES": f"odial-test-{os.getpid()}", "ODIAL_LOG": "odial=debug"}
        self.process = subprocess.Popen(
            [PROGRAM], env=environment, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL)
        try:
            def is_ready():
                assert self.process.poll() is None, f"odial has ended: {self.log()}"
                return "at the screen" in self.log()
            wait_until("odial is at the screen", is_ready)
            # It waits until no finger can be left from before its start.
            time.sleep(0.6)
            pad.swipe()
            expect("light after a swipe", True, pad.ask())
        except BaseException:
            keep_picture()
            self.kill()
            raise
        return self

    def __exit__(self, kind, *_):
        if kind:
            keep_picture()
        self.kill()

    def kill(self):
        self.process.kill()
        self.process.wait()

    def log(self):
        file = self.folder / "odial" / "odial.log"
        return file.read_text(errors="replace") if file.exists() else ""

    def steps(self):
        return self.turned.read_text().split() if self.turned.exists() else []

    def turn(self, start, end, count):
        """The steps that this makes. Each one is a command, which takes a moment."""
        before = len(self.steps())
        pad.turn(start, end)
        try:
            wait_until("steps", lambda: len(self.steps()) >= before + count, 5)
        except AssertionError:
            pass
        # For one too many.
        time.sleep(0.5)
        return self.steps()[before:]


class Probe:
    """The window of probe.py, in front and with the pointer above it."""

    def __enter__(self):
        self.folder = Path(tempfile.mkdtemp())
        self.file = self.folder / "events.txt"
        self.process = subprocess.Popen([sys.executable, HERE / "probe.py", self.file])
        try:
            wait_until(
                "the probe", lambda: self.file.exists() and "ready" in self.file.read_text())
            bring_to_front(wait_until("its window", lambda: find(title="Probe of odial")))
        except BaseException:
            self.__exit__(True)
            raise
        put_pointer(450, 330)
        self.events()
        return self

    def __exit__(self, kind, *_):
        if kind:
            keep_picture()
        self.process.kill()
        self.process.wait()
        shutil.rmtree(self.folder, ignore_errors=True)

    def events(self, *names):
        """Those with one of the names, since the last call."""
        time.sleep(0.4)
        events = self.file.read_text().splitlines()
        self.seen, new = len(events), events[getattr(self, "seen", 0):]
        return [event for event in new if event in names]


CLICKS = ("press 1", "release 1", "press 2", "release 2", "press 3", "release 3")


def a_swipe_switches_the_dial_and_its_light():
    with Odial("swipe") as odial:
        expect("steps", ["other+"] * 3, odial.turn(0, 105, 3))
        pad.swipe()
        expect("light after another swipe", False, pad.ask())
        expect("steps without the dial", [], odial.turn(0, 105, 0))


def the_pointer_stays_during_a_full_circle():
    with Probe() as probe:
        before = pointer()
        pad.turn(0, 375)
        assert before != pointer(), "the pointer does not follow a finger without odial either"
        put_pointer(450, 330)
        with Odial("circle") as odial:
            put_pointer(450, 330)
            probe.events()
            expect("steps", ["other+"] * 12, odial.turn(0, 375, 12))
            expect("steps back", ["other-"] * 12, odial.turn(374, -1, 12))
            expect("pointer", (450, 330), pointer())
            expect("clicks", [], probe.events(*CLICKS))
            pad.stroke([(2000 + step * 20, 1200) for step in range(40)])
            assert pointer() != (450, 330), "the pointer does not move beside the dial"


def taps_on_the_dial_click_nothing():
    with Probe() as probe, Odial("taps"):
        put_pointer(450, 330)
        probe.events()
        for _ in range(3):
            pad.tap(BESIDE)
        expect("clicks beside the dial", ["press 1", "release 1"] * 3, probe.events(*CLICKS))
        put_pointer(450, 330)
        for place in (CENTRE, ring(90)):
            for _ in range(20):
                pad.tap(place)
            expect(f"clicks at {place}", [], probe.events(*CLICKS))
            expect(f"pointer after taps at {place}", (450, 330), pointer())
        pad.tap(BESIDE)
        expect("clicks afterwards", ["press 1", "release 1"], probe.events(*CLICKS))


def a_press_that_ends_on_the_dial_is_released():
    with Probe() as probe, Odial("press"):
        put_pointer(450, 330)
        probe.events()
        pad.rest((1400, 573), 0.1)
        pad.stroke([(1400 - step * 20, 573) for step in range(35)], lift=False, pressed=True)
        expect("the button while it is down", True, desktop.is_pressed())
        pad.stroke([(700, 573)] * 5, 0.05)
        expect("the button afterwards", False, desktop.is_pressed())
        expect("clicks", ["press 1", "release 1"], probe.events(*CLICKS))
        pad.stroke([(2000 + step * 10, 1200) for step in range(20)])
        expect("dragging afterwards", [], probe.events("drag"))


def a_button_from_before_the_touch_is_released():
    with Probe() as probe, Odial("button"):
        put_pointer(450, 330)
        probe.events()
        pad.mouse(pressed=True)
        pad.rest(ring(90), 0.3)
        expect("the button while it is down", True, desktop.is_pressed())
        pad.mouse(pressed=False)
        pad.rest(ring(90), 0.1)
        expect("the button afterwards", False, desktop.is_pressed())
        pad.lift(ring(90))
        expect("clicks", ["press 1", "release 1"], probe.events(*CLICKS))


def rest_with_another_mouse():
    """A finger rests on the ring, and another mouse moves meanwhile. It stays down."""
    pad.rest(ring(90), 0.3)
    before = pointer()
    for _ in range(20):
        pad.frame(*ring(90))
        pad.mouse(x=5, y=3)
    return before, pointer()


def a_resting_finger_stops_another_mouse_but_not_its_wheel():
    with Probe() as probe, Odial("rest"):
        put_pointer(450, 330)
        pad.mouse(x=20)
        assert pointer() != (450, 330), "the other mouse does not work at all"
        before, after = rest_with_another_mouse()
        expect("pointer with a finger on the dial", before, after)
        probe.events()
        # Right after a frame: without any for a moment, odial takes the finger as lifted.
        pad.rest(ring(90), 0.3)
        pad.mouse(wheel=1)
        pad.rest(ring(90), 0.1)
        expect("wheel with a finger on the dial", ["wheel"], probe.events("wheel"))
        pad.lift(ring(90))
        time.sleep(0.3)
        pad.mouse(x=20)
        assert pointer() != after, "the other mouse does not work after the lift"


def a_killed_odial_lets_go_of_the_pointer():
    with Odial("kill") as odial:
        put_pointer(450, 330)
        before, after = rest_with_another_mouse()
        expect("pointer with a finger on the dial", before, after)
        odial.kill()
        for _ in range(5):
            pad.frame(*ring(90))
            pad.mouse(x=10)
        found = pointer()
        pad.lift(ring(90))
        assert found != after, "another mouse does not work after odial was killed"


def the_dial_has_the_menu_of_the_program_in_front():
    folder = RESULTS / "pages"
    folder.mkdir(parents=True)
    for name in ("Alpha", "Beta"):
        (folder / f"{name}.html").write_text(f"<title>{name} page</title>{name}")
    firefox = next(path for path in (
        Path(os.environ["ProgramFiles"]) / "Mozilla Firefox" / "firefox.exe",) if path.exists())
    started = [
        subprocess.Popen(["notepad.exe"]),
        subprocess.Popen([firefox, "-no-remote", "-profile", tempfile.mkdtemp(),
                          *((folder / f"{name}.html").as_uri() for name in ("Alpha", "Beta"))]),
    ]
    subprocess.run(["explorer.exe", str(folder)])
    subprocess.run(["cmd", "/c", "start", "ms-settings:about"])
    apps = {
        "alpha": 'title = ["Alpha page"]',
        "browser": 'match = ["firefox"]',
        "notepad": 'match = ["=notepad"]',
        "folder": 'match = ["explorer"]',
        "settings": 'match = ["systemsettings"]',
    }
    try:
        places = {
            "notepad": wait_until("Notepad", lambda: find("notepad.exe")),
            "folder": wait_until("a folder", lambda: find("explorer.exe", "CabinetWClass"), 20),
            "settings": wait_until(
                "the settings of Windows",
                lambda: find(kind="ApplicationFrameWindow", title="Settings"), 30),
            "the desktop": desktop.user32.FindWindowW("Progman", None),
            "the taskbar": desktop.user32.FindWindowW("Shell_TrayWnd", None),
        }
        browser = wait_until("Firefox", lambda: find("firefox.exe", title="page"), 60)
        with Odial("programs", apps) as odial:
            wrong = []

            def expect_menu(name, place):
                # Windows tells odial of the change a moment later.
                time.sleep(0.7)
                before = desktop.in_front()
                steps = odial.turn(0, 42, 1)
                fronts = f"(in front: {before}, afterwards {desktop.in_front()})"
                if steps != [f"{name}+"]:
                    wrong.append(f"{place} has {steps} {fronts}")
                    print(wrong[-1], flush=True)

            order = ["notepad", "the desktop", "folder", "the taskbar", "settings", "folder",
                     "notepad", "the taskbar"]
            for place in order:
                bring_to_front(places[place])
                expect_menu("other" if place.startswith("the ") else place, place)

            bring_to_front(browser)
            seen = set()
            for _ in range(3):
                name = "alpha" if "Alpha" in desktop.title_of(browser) else "browser"
                seen.add(name)
                expect_menu(name, desktop.title_of(browser))
                title = desktop.title_of(browser)
                desktop.press(desktop.CONTROL, desktop.TAB)
                wait_until("another tab", lambda: desktop.title_of(browser) != title)
            expect("tabs", {"alpha", "browser"}, seen)
            assert not wrong, "wrong menus:\n" + "\n".join(wrong)
    except BaseException:
        keep_picture()
        raise
    finally:
        for process in started:
            process.kill()
        for program in ("firefox.exe", "SystemSettings.exe"):
            subprocess.run(["taskkill", "/f", "/im", program], capture_output=True)
        if window := find("explorer.exe", "CabinetWClass"):
            desktop.user32.PostMessageW(window, 0x10, 0, 0)


TESTS = [
    a_swipe_switches_the_dial_and_its_light,
    the_pointer_stays_during_a_full_circle,
    taps_on_the_dial_click_nothing,
    a_press_that_ends_on_the_dial_is_released,
    a_button_from_before_the_touch_is_released,
    a_resting_finger_stops_another_mouse_but_not_its_wheel,
    a_killed_odial_lets_go_of_the_pointer,
    the_dial_has_the_menu_of_the_program_in_front,
]

shutil.rmtree(RESULTS, ignore_errors=True)
RESULTS.mkdir(parents=True)
# A finger that moves the pointer shows that Windows has set the touchpad up.
desktop.put_pointer(300, 300)
pad.stroke([(2000 + step * 20, 1200) for step in range(40)])
if pointer() == (300, 300):
    sys.exit("The virtual touchpad does not move the pointer, so nothing was tested.")
failed = []
for test in TESTS:
    current = test.__name__
    start = time.monotonic()
    try:
        test()
        print(f"ok: {test.__name__} ({time.monotonic() - start:.1f} s)", flush=True)
    except Exception:
        failed.append(test.__name__)
        print(f"FAILED: {test.__name__}", flush=True)
        traceback.print_exc(file=sys.stdout)
        sys.stdout.flush()
print(f"{len(TESTS) - len(failed)} of {len(TESTS)} passed")
sys.exit(1 if failed else 0)
