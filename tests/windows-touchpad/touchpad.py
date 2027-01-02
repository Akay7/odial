"""The virtual touchpad of driver.c, which also has a mouse, as the real one does."""

import math
import struct
import time

PIPE = r"\\.\pipe\odial-virtual-touchpad"
FINGERS = 5
CENTRE = (586, 573)
# Outside the dial, where a press is a left click.
BESIDE = (2000, 1200)


def ring(angle):
    """A place on the ring, in degrees from the top."""
    return (CENTRE[0] + 320 * math.sin(math.radians(angle)),
            CENTRE[1] - 320 * math.cos(math.radians(angle)))


class Touchpad:
    def __init__(self):
        self.pipe = open(PIPE, "r+b", buffering=0)
        self.started = time.monotonic()
        self.light = None
        self.ask()

    def _send(self, message):
        self.pipe.write(message)
        answer = self.pipe.read(4096)
        while answer and answer[0]:
            report, answer = answer[1:1 + answer[0]], answer[1 + answer[0]:]
            if report[:3] == b"\x0d\x14\x03" and report[3] in (0, 1):
                self.light = report[3] == 1

    def ask(self):
        """Learns whether the light is on."""
        self._send(b"q")
        return self.light

    def frame(self, x, y, touching=True, pressed=False):
        scan = int((time.monotonic() - self.started) * 10_000) & 0xFFFF
        finger = struct.pack("<BHH", 0b11 if touching else 0b01, int(x), int(y))
        rest = bytes(5 * (FINGERS - 1) + 19)
        self._send(struct.pack("<BBH", 4, 1 << 4 | pressed, scan) + finger + rest)

    def stroke(self, points, seconds=0.4, lift=True, pressed=False):
        """Moves a finger along the points."""
        points = list(points)
        for point in points:
            self.frame(*point, pressed=pressed)
            time.sleep(seconds / len(points))
        if lift:
            self.frame(*points[-1], touching=False)
            time.sleep(0.3)

    def rest(self, point, seconds):
        """A finger that stays where it is, and stays down."""
        self.stroke([point] * max(1, int(seconds / 0.008)), seconds, lift=False)

    def lift(self, point):
        self.frame(*point, touching=False)
        time.sleep(0.3)

    def tap(self, point):
        # Longer than a double click after the last one.
        self.stroke([point] * 6, 0.05)
        time.sleep(0.4)

    def swipe(self):
        """From the corner icon towards the centre of the touchpad."""
        self.stroke([(3900 - step * 70, 100 + step * 45) for step in range(12)])

    def turn(self, start, end):
        """Turns along the ring, clockwise if `end` is larger."""
        step = 3 if end > start else -3
        self.stroke([ring(angle) for angle in range(start, end, step)], abs(end - start) / 130)

    def mouse(self, x=0, y=0, wheel=0, pressed=False):
        """What another mouse does. Windows tells odial of it like of every real one."""
        self._send(struct.pack("<BBbbb", 1, pressed, x, y, wheel))
        time.sleep(0.02)
