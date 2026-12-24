"""What the screen shows, read from the graphics card. No desktop has to allow that."""

import ctypes
import fcntl
import mmap
import os
import struct
from pathlib import Path


def _ask(card, number, layout, *values):
    """One of the ioctls of `drm_mode.h`, which answer in the same memory."""
    data = bytearray(struct.pack(layout, *values))
    fcntl.ioctl(card, 3 << 30 | len(data) << 16 | ord("d") << 8 | number, data)
    return struct.unpack(layout, data)


def pixel(x, y):
    """Red, green and blue at a place in the picture of the first screen."""
    card = os.open(next(Path("/dev/dri").glob("card*")), os.O_RDWR)
    try:
        # DRM_IOCTL_MODE_GETRESOURCES: first how many there are, then the outputs themselves.
        resources = "=4Q8I"
        crtcs = _ask(card, 0xA0, resources, *[0] * 12)[5]
        numbers = bytearray(4 * crtcs)
        address = ctypes.addressof(ctypes.c_char.from_buffer(numbers))
        _ask(card, 0xA0, resources, 0, address, 0, 0, 0, crtcs, *[0] * 6)
        crtc = struct.unpack_from("=I", numbers)[0]
        # DRM_IOCTL_MODE_GETCRTC, _GETFB and _MAP_DUMB
        picture = _ask(card, 0xA1, "=Q7I68s", 0, 0, crtc, 0, 0, 0, 0, 0, b"")[3]
        _, width, height, pitch, bits, _, handle = _ask(card, 0xAD, "=7I", picture, *[0] * 6)
        assert bits == 32 and x < width and y < height, f"{width} x {height} with {bits} bits"
        offset = _ask(card, 0xB3, "=2IQ", handle, 0, 0)[2]
        with mmap.mmap(card, pitch * height, mmap.MAP_SHARED, mmap.PROT_READ, offset=offset) as memory:
            blue, green, red, _ = memory[y * pitch + 4 * x:][:4]
        return red, green, blue
    finally:
        os.close(card)
