"""What the tests need from Windows."""

import ctypes
import subprocess
import time
from ctypes import wintypes
from pathlib import Path

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
user32.GetForegroundWindow.restype = wintypes.HWND
user32.FindWindowW.restype = wintypes.HWND
kernel32.OpenProcess.restype = wintypes.HANDLE
VISIT = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
LEFT_BUTTON, CONTROL, TAB, NOTHING = 0x01, 0x11, 0x09, 0xE8
KEY_UP, RESTORE = 2, 9


def wait_until(what, condition, seconds=10):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if result := condition():
            return result
        time.sleep(0.05)
    raise AssertionError(f"{what}: not within {seconds} s")


def pointer():
    point = wintypes.POINT()
    if not user32.GetCursorPos(ctypes.byref(point)):
        raise ctypes.WinError(ctypes.get_last_error())
    return point.x, point.y


def put_pointer(x, y):
    user32.SetCursorPos(x, y)
    time.sleep(0.1)


def is_pressed(key=LEFT_BUTTON):
    return user32.GetAsyncKeyState(key) & 0x8000 != 0


def press(*keys):
    for key in keys:
        user32.keybd_event(key, 0, 0, 0)
    for key in reversed(keys):
        user32.keybd_event(key, 0, KEY_UP, 0)
    time.sleep(0.1)


def title_of(window):
    text = ctypes.create_unicode_buffer(512)
    user32.GetWindowTextW(window, text, len(text))
    return text.value


def class_of(window):
    text = ctypes.create_unicode_buffer(256)
    user32.GetClassNameW(window, text, len(text))
    return text.value


def program_of(window):
    process = wintypes.DWORD()
    user32.GetWindowThreadProcessId(window, ctypes.byref(process))
    handle = kernel32.OpenProcess(0x1000, False, process.value)
    path, length = ctypes.create_unicode_buffer(1024), wintypes.DWORD(1024)
    if not handle or not kernel32.QueryFullProcessImageNameW(
            wintypes.HANDLE(handle), 0, path, ctypes.byref(length)):
        return ""
    kernel32.CloseHandle(wintypes.HANDLE(handle))
    return Path(path.value).name.lower()


def windows():
    found = []
    user32.EnumWindows(VISIT(lambda window, _: found.append(window) or True), 0)
    return [window for window in found if user32.IsWindowVisible(window)]


def describe(window):
    return f"{program_of(window)} {class_of(window)} {title_of(window)!r}" if window else "nothing"


def in_front():
    return describe(user32.GetForegroundWindow())


def find(program="", kind="", title=""):
    """The first visible window that fits. Empty fits all."""
    for window in windows():
        if (program in ("", program_of(window)) and kind in ("", class_of(window))
                and title in title_of(window) and title_of(window)):
            return window
    return None


def bring_to_front(window):
    """Windows only allows it to whoever has just had input, so a key that means nothing comes
    first."""
    def is_there():
        if user32.GetForegroundWindow() == window:
            return True
        press(NOTHING)
        if user32.IsIconic(wintypes.HWND(window)):
            user32.ShowWindow(wintypes.HWND(window), RESTORE)
        user32.SetForegroundWindow(wintypes.HWND(window))
        return False
    try:
        wait_until("to the front", is_there, 5)
    except AssertionError:
        raise AssertionError(f"{describe(window)} does not come to the front of {in_front()}") from None


def take_picture(file):
    script = ("Add-Type -AssemblyName System.Windows.Forms, System.Drawing;"
              "$area = [Windows.Forms.SystemInformation]::VirtualScreen;"
              "$picture = New-Object Drawing.Bitmap $area.Width, $area.Height;"
              "$canvas = [Drawing.Graphics]::FromImage($picture);"
              "$canvas.CopyFromScreen($area.Location, [Drawing.Point]::Empty, $area.Size);"
              f"$picture.Save('{file}')")
    subprocess.run(["powershell", "-NoProfile", "-Command", script], timeout=60)
