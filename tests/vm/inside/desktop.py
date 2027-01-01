"""The installed odial and the desktop around it."""

import fcntl
import json
import os
import select
import struct
import subprocess
import time
from pathlib import Path

HERE = Path(__file__).parent
LIMIT = 20


def run(*command, check=True):
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if check and done.returncode:
        raise AssertionError(f"{' '.join(command)}: {done.stdout.strip()}")
    return done.stdout.strip()


def until(what, condition, limit=LIMIT):
    """Waits for a state, because machines differ in speed."""
    end = time.monotonic() + limit
    while not (result := condition()):
        if time.monotonic() > end:
            raise AssertionError(f"waited {limit} s in vain: {what}")
        time.sleep(0.05)
    return result


def install():
    """As the README says."""
    run("groupadd", "--force", "--system", "odial")
    for mode, group, source, target in [
        ("644", "root", "dist/70-odial.rules", "/etc/udev/rules.d/70-odial.rules"),
        ("2755", "odial", "odial", "/usr/local/bin/odial"),
        ("755", "root", "odial-display", "/usr/local/bin/odial-display"),
        ("755", "root", "odial-settings", "/usr/local/bin/odial-settings"),
        ("644", "root", "dist/odial-settings.desktop", "/usr/local/share/applications/odial-settings.desktop"),
        ("644", "root", "dist/odial.service", "/etc/systemd/user/odial.service"),
        ("644", "root", "dist/odial-display.service", "/etc/systemd/user/odial-display.service"),
    ]:
        run("install", "-D", f"--group={group}", f"--mode={mode}", HERE.parent / source, target)
    run("systemctl", "--global", "enable", "odial", "odial-display")
    run("udevadm", "control", "--reload")
    run("modprobe", "uinput")
    run("udevadm", "trigger", "--settle", "/dev/uinput")


class Session:
    """A user at a terminal, with KWin."""

    def __init__(self, user, terminal):
        self.user, self.terminal = user, terminal
        self.config = Path(f"/home/{user}/.config/odial/config.toml")

    def start(self):
        drop_in = Path(f"/run/systemd/system/session@{self.terminal}.service.d/user.conf")
        drop_in.parent.mkdir(parents=True, exist_ok=True)
        drop_in.write_text(f"[Service]\nUser={self.user}\n")
        run("systemctl", "daemon-reload")
        self.show()
        run("systemctl", "start", f"session@{self.terminal}.service")
        # odial also works without it, so it does not wait for KWin.
        until("KWin can run scripts", lambda: "org.kde.kwin.Scripting" in self.run(
            "busctl", "--user", "introspect", "org.kde.KWin", "/Scripting", check=False))
        until("odial and its display run", lambda: self.state("odial") == self.state("odial-display") == "active")
        until("odial is ready", lambda: "ready;" in self.log("odial"))

    def show(self):
        run("chvt", str(self.terminal))

    def run(self, *command, check=True):
        return run("systemd-run", "--quiet", "--user", f"--machine={self.user}@", "--pipe",
                   "--wait", "--collect", *command, check=check)

    def start_program(self, name, *command):
        self.systemctl("reset-failed", f"{name}.service", check=False)
        run("systemd-run", "--quiet", "--user", f"--machine={self.user}@", "--collect",
            f"--unit={name}", *command)

    def systemctl(self, *arguments, check=True):
        return run("systemctl", "--user", f"--machine={self.user}@", *arguments, check=check)

    def state(self, unit):
        return self.systemctl("is-active", unit, check=False)

    def process(self, unit):
        return self.systemctl("show", "--property=MainPID", "--value", unit)

    def log(self, unit):
        user = run("id", "--user", self.user)
        return run("journalctl", "--boot", "--output=cat", f"_UID={user}", f"_SYSTEMD_USER_UNIT={unit}.service")

    def configure(self, text):
        self.config.parent.mkdir(parents=True, exist_ok=True)
        self.config.write_text(text)
        run("chown", "--recursive", self.user, f"/home/{self.user}/.config")

    def choose_colours(self):
        """As on every desktop of KDE. Without them, the settings window first asks for light or dark."""
        groups = {
            "Window": ("BackgroundNormal", "ForegroundNormal", "ForegroundInactive", "ForegroundNegative",
                       "DecorationFocus"),
            "View": ("BackgroundNormal",),
            "Button": ("BackgroundNormal",),
            "Selection": ("BackgroundNormal", "ForegroundNormal"),
        }
        lines = [f"[Colors:{group}]\n" + "".join(
            f"{name}={'240,240,240' if name.startswith('Background') else '30,30,30'}\n" for name in names)
            for group, names in groups.items()]
        (self.config.parent.parent / "kdeglobals").write_text("".join(lines))
        run("chown", "--recursive", self.user, f"/home/{self.user}/.config")

    def reload(self):
        self.systemctl("reload", "odial", "odial-display")

    def windows(self):
        """From the lowest to the highest: class, place, and whether it is the active one."""
        return self._ask_kwin("""workspace.stackingOrder.map(window => ({
                name: String(window.resourceClass), active: window === workspace.activeWindow,
                x: window.frameGeometry.x, y: window.frameGeometry.y,
                width: window.frameGeometry.width, height: window.frameGeometry.height,
                screen: [workspace.activeScreen.geometry.width, workspace.activeScreen.geometry.height],
            }))""")

    def cursor(self):
        return tuple(self._ask_kwin("[workspace.cursorPos.x, workspace.cursorPos.y]"))

    def middle(self, name):
        """Of the window without its title bar."""
        return tuple(self._ask_kwin(f"""[{self._window(name)}.clientGeometry].map(
            place => [place.x + place.width / 2, place.y + place.height / 2])[0]"""))

    def activate(self, name):
        self._ask_kwin(f"(workspace.activeWindow = {self._window(name)}) && []")

    def activate_none(self):
        self._ask_kwin("(workspace.activeWindow = null) || []")

    def minimise(self, name, minimised=True):
        self._ask_kwin(f"[{self._window(name)}.minimized = {str(minimised).lower()}] && []")

    def fill_screen(self, name, fill):
        self._ask_kwin(f"[{self._window(name)}.fullScreen = {str(fill).lower()}] && []")

    def move(self, name, distance):
        """To the right, or to the left if it is negative."""
        window = self._window(name)
        self._ask_kwin(f"""[{window}].map(window => {{
            const place = window.frameGeometry;
            window.frameGeometry = {{ x: place.x + {distance}, y: place.y, width: place.width, height: place.height }};
        }}) && []""")

    def close(self, name):
        self._ask_kwin(f"{self._window(name)}.closeWindow() || []")

    def add_shortcut(self, name, shortcut):
        """A global one, such as Plasma has for the volume. Here is only KWin, which has none for media keys."""
        script = Path(f"/tmp/{name}.js")
        script.write_text(f"""registerShortcut("{name}", "{name}", "{shortcut}", () => print("carried out {name}."));""")
        script.chmod(0o644)
        kwin = ("busctl", "--user", "call", "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting")
        self.run(*kwin, "loadScript", "ss", str(script), name)
        self.run(*kwin, "start")
        until(f"KWin has {name}", lambda: name in self.run(
            "busctl", "--user", "call", "org.kde.kglobalaccel", "/component/kwin",
            "org.kde.kglobalaccel.Component", "shortcutNames", check=False))

    def carried_out(self, name):
        """How often."""
        return run("journalctl", "--boot", "--output=cat").count(f"carried out {name}.")

    def _window(self, name):
        return f'workspace.stackingOrder.find(window => String(window.resourceClass) === "{name}")'

    def _ask_kwin(self, expression):
        """The value of an expression that a script inside KWin calculates."""
        mark = f"odial-tests-{time.monotonic_ns()}"
        script = Path(f"/tmp/{mark}.js")
        script.write_text(f'print("{mark}" + JSON.stringify({expression}));')
        script.chmod(0o644)
        kwin = ("busctl", "--user", "call", "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting")
        self.run(*kwin, "loadScript", "ss", str(script), mark)
        self.run(*kwin, "start")

        def answer():
            log = run("journalctl", "--boot", "--output=cat", "--lines=200")
            lines = [line.split(mark, 1)[1] for line in log.splitlines() if mark + "[" in line]
            return lines and lines[-1]
        found = json.loads(until("KWin tells its windows", answer))
        self.run(*kwin, "unloadScript", "s", mark)
        return found


class Events:
    """What arrives from one of odial's virtual devices."""

    KEY, RELATIVE, ABSOLUTE = 1, 2, 3

    def __init__(self, name):
        self.name, self.file = name, None

    def find(self, fits=lambda folder: True):
        """Its file, if there is such a device."""
        for name in Path("/sys/class/input").glob("event*/device/name"):
            # It can go away at any moment, because a reload may replace it.
            try:
                if name.read_text().strip() == self.name and fits(name.parent):
                    return f"/dev/input/{name.parent.parent.name}"
            except OSError:
                pass
        return None

    def exist(self):
        """Without a device, nothing can be sent."""
        return self.find() is not None

    def open(self, fits=lambda folder: True):
        if self.file is not None:
            os.close(self.file)
            self.file = None

        def opened():
            # udev may not be done with a new one.
            try:
                path = self.find(fits)
                return path and os.open(path, os.O_RDONLY | os.O_NONBLOCK)
            except OSError:
                return None
        self.file = until(f"odial has the device {self.name}", opened)

    def read(self, wait=1, kinds=(KEY, ABSOLUTE)):
        """Kind, code and value of each event since `open` or the last call."""
        events, end = [], time.monotonic() + wait
        while select.select([self.file], [], [], max(0, end - time.monotonic()))[0]:
            data = os.read(self.file, 24 * 64)
            events += [event[2:] for event in struct.iter_unpack("<qqHHi", data) if event[2] in kinds]
        return events

    def is_down(self, code):
        state = fcntl.ioctl(self.file, 2 << 30 | 96 << 16 | ord("E") << 8 | 0x18, bytes(96))  # EVIOCGKEY
        return bool(state[code // 8] >> code % 8 & 1)


class Keys(Events):
    """Those of the device for keys, scrolling and movements."""

    def __init__(self):
        super().__init__("odial DialPad")

    def listen(self, code):
        """To the device that can send this key."""
        def offers(folder):
            groups = (folder / "capabilities/key").read_text().split()[::-1]
            return code // 64 < len(groups) and int(groups[code // 64], 16) >> code % 64 & 1
        self.open(offers)

    def pressed(self, wait=1):
        """The codes of the keys pressed since `listen`, or since the last call."""
        return [code for kind, code, value in self.read(wait) if kind == self.KEY and value == 1]
