"""Simulated input devices. The kernel's own drivers take them for real ones."""

import os
import struct
import threading
import time
from pathlib import Path

DESTROY, OUTPUT, GET_REPORT, GET_REPORT_REPLY = 1, 6, 9, 10
CREATE2, INPUT2, SET_REPORT, SET_REPORT_REPLY = 11, 12, 13, 14
BUS_USB, BUS_I2C = 0x03, 0x18


class Device:
    def __init__(self, name, bus, vendor, product, descriptor):
        self.features = {}
        self.file = os.open("/dev/uhid", os.O_RDWR)
        request = struct.pack(
            "<I128s64s64sHHIIII", CREATE2, name.encode(), b"", b"",
            len(descriptor), bus, vendor, product, 0, 0)
        os.write(self.file, request + descriptor)
        threading.Thread(target=self._answer, daemon=True).start()

    def send(self, report):
        os.write(self.file, struct.pack("<IH", INPUT2, len(report)) + report)

    def feature_was_set(self, report):
        """The driver or a program has sent a feature report."""

    def _answer(self):
        while event := os.read(self.file, 4400):
            kind, = struct.unpack_from("<I", event)
            if kind == GET_REPORT:
                request, number = struct.unpack_from("<IB", event, 4)
                data = self.features.get(number, bytes([number]))
                os.write(self.file, struct.pack("<IIHH", GET_REPORT_REPLY, request, 0, len(data)) + data)
            elif kind == SET_REPORT:
                request, _, _, size = struct.unpack_from("<IBBH", event, 4)
                self.feature_was_set(event[12:12 + size])
                os.write(self.file, struct.pack("<IIH", SET_REPORT_REPLY, request, 0))


class Touchpad(Device):
    """That of the ProArt PX13, with its light."""

    WIDTH, HEIGHT = 4010, 2443
    FINGERS = 5

    def __init__(self):
        self.light = False
        self.switched = 0
        self.started = time.monotonic()
        descriptor = bytes.fromhex((Path(__file__).parent / "touchpad.hex").read_text())
        super().__init__("ASCF1A03:00 2808:0357", BUS_I2C, 0x2808, 0x0357, descriptor)
        # At most 5 fingers, pressed like one button, and approved by Microsoft.
        self.features = {2: bytes([2, 5]), 7: bytes([7, 0]), 8: bytes([8]) + bytes(256)}

    def feature_was_set(self, report):
        if report[:3] == b"\x0d\x14\x03" and report[3] in (0, 1):
            on = report[3] == 1
            self.switched += on != self.light
            self.light = on

    def frame(self, x, y, touching=True):
        scan = int((time.monotonic() - self.started) * 10_000) & 0xFFFF
        finger = struct.pack("<BHH", 0b11 if touching else 0b01, int(x), int(y))
        self.send(struct.pack("<BBH", 4, 1 << 4, scan) + finger + bytes(5 * (self.FINGERS - 1) + 19))

    def stroke(self, points, seconds=0.4, lift=True):
        """Moves a finger along the points."""
        for point in points:
            self.frame(*point)
            time.sleep(seconds / len(points))
        if lift:
            self.frame(*points[-1], touching=False)
            time.sleep(0.05)


class Keyboard(Device):
    """With the simple reports that every BIOS knows."""

    ENTER, ESCAPE, F12 = 0x28, 0x29, 0x45
    # For `hold`: a bit of the first byte, not a key like the others.
    LEFT_CTRL, LEFT_SHIFT, LEFT_ALT = 0x01, 0x02, 0x04

    def __init__(self):
        super().__init__("Test Keyboard", BUS_USB, 0x1234, 0x5679, bytes.fromhex(
            "05010906a101" "050719e029e71500250175019508" "8102" "95017508" "8103"
            "9506750815002565050719002965" "8100" "c0"))

    def press(self, key):
        for report in (bytes([0, 0, key]) + bytes(5), bytes(8)):
            self.send(report)
            time.sleep(0.05)

    def hold(self, modifiers):
        """Until the next call, and none with 0. The desktop needs a moment to tell it to odial."""
        self.send(bytes([modifiers]) + bytes(7))
        time.sleep(0.5)


class Mouse(Device):
    """Reports where on the screen it is, from 0 to 1, like a tablet."""

    def __init__(self):
        super().__init__("Test Mouse", BUS_USB, 0x1234, 0x5678, bytes.fromhex(
            "05010902a1010901a100"
            "0509190129031500250195037501810295017505" "8103"
            "0501093009311500" "26ff7f" "350046ff7f" "751095028102" "c0c0"))
        self.place = (0.0, 0.0)

    def _report(self, pressed):
        x, y = (int(part * 0x7FFF) for part in self.place)
        self.send(struct.pack("<BHH", int(pressed), x, y))
        time.sleep(0.05)

    def move(self, x, y):
        self.place = (x, y)
        self._report(False)

    def click(self, x, y):
        self.move(x, y)
        self._report(True)
        self._report(False)
