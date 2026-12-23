"""What the scenarios of the approved scene measure on ka-desk's page: the sun, its rays and its
ring, the gate with its plate, the post, the light running stone and its ball, the water lines, and
where each object stands on the water plane. It defines no step.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`). It names no module and no function of ka-desk's code.

What these scenarios rely on, beyond what `features/steps/scene_and_frame_steps.py` and
`features/motion_page.py` already name for the scene — the contract the design makes testable
through the browser way in:

1. **The sun, its rays and its ring.** Each is an object of the scene: an element inside the scene
   that carries `data-scene-object` with the value `sun`, `rays` or `ring`. Everything each draws
   lies inside that element. The sun's swell and the turn of the rays and of the ring are drawn as
   a transform, of the object's element or of an element inside it.
2. **The plate.** Each gate's plate is an object of the scene that carries `data-scene-object`
   with the value `plate`, and `data-scene-for` with the name, exactly as the server gives it, of
   the station whose gate carries it. The element that carries it is the plate itself: its ground,
   its outline, its shadow, its corner and its text are that element's own.
3. **The water plane.** The stones lie on it and the gates and posts stand on it. It is an element
   of the scene tilted 64 degrees away about the horizontal axis (DESIGN.md § Elevation & Depth,
   Water plane), and every stone, gate and post lies inside it. The water lines are drawn on a
   plane tilted the same way.

A step that looks at pixels takes a screenshot of the window with the parts and the header made
invisible for that one look, so that what it reads is the scene's own drawing, and puts them back
at once. A step that reads what stands in front of what asks the browser which elements are drawn
at a point, with the scene's elements made hit-testable for that one look, and puts them back at
once. A step that reads places on the water plane draws the plane untilted for that one look, and
puts it back at once. None of these changes a word, a box of the parts or a reading.
"""

from __future__ import annotations

import struct
import time
import zlib
from collections.abc import Callable


# DESIGN.md's colours (its frontmatter), as the browser draws them.
INK = (0x15, 0x17, 0x1A)
PAPER = (0xFB, 0xFB, 0xF6)
WHITE = (0xFF, 0xFF, 0xFF)
PRIMARY = (0x1F, 0x3F, 0xD1)
FINISH = (0xFF, 0xC8, 0x3D)
SKY = (0xDC, 0xE5, 0xFB)
WATER = (0xBF, 0xE3, 0xD0)
WATER_SHADE = (0x7F, 0xB3, 0x9D)
# {colors.rays}, rgba(236, 118, 34, 0.74), drawn over {colors.sky}.
RAYS_OVER_SKY = tuple(round(0.74 * c + 0.26 * s) for c, s in zip((236, 118, 34), SKY))

# The design's tilt of the water plane (DESIGN.md § Elevation & Depth, Water plane).
TILT_DEGREES = 64.0
TILT_TOLERANCE = 1.5

# The approved running reference's water plane, 1400 by 1600, and the places it draws its objects
# at (docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html
# lines 30, 102-117, 124-140): a stone's place is its centre, a gate's or a post's its foot.
REFERENCE_PLANE = (1400.0, 1600.0)
REFERENCE_STONES = (
    (500, 1560), (560, 1460), (610, 1340), (670, 1258), (740, 1176), (800, 1094), (820, 1012),
    (780, 930), (710, 848), (640, 766), (600, 684), (640, 602), (710, 520),
)
REFERENCE_GATE = (740, 1600 - 1170)
REFERENCE_POSTS = ((670, 1600 - 1270), (630, 1600 - 1350), (660, 1600 - 1430), (710, 1600 - 1510))

POLL_SECONDS = 0.1


def wait_until(check: Callable[[], bool], timeout_ms: int, failure: Callable[[], str]) -> None:
    deadline = time.monotonic() + timeout_ms / 1000
    while True:
        if check():
            return
        if time.monotonic() >= deadline:
            raise AssertionError(failure())
        time.sleep(POLL_SECONDS)


# ---------------------------------------------------------------------------------------------
# Colour


def luminance(rgb: tuple[float, ...]) -> float:
    """The relative luminance DESIGN.md RN-2 states (sRGB)."""

    def channel(value: float) -> float:
        c = value / 255
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4

    r, g, b = rgb[:3]
    return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)


def contrast(a: tuple[float, ...], b: tuple[float, ...]) -> float:
    la, lb = luminance(a), luminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def near(a: tuple[float, ...], b: tuple[float, ...], within: float = 14) -> bool:
    return all(abs(x - y) <= within for x, y in zip(a[:3], b[:3]))


def is_ink(rgb: tuple[float, ...]) -> bool:
    return luminance(rgb) < 0.06


# ---------------------------------------------------------------------------------------------
# Pixels


class Shot:
    """A screenshot's pixels, in CSS pixels of the window (the page draws at scale 1)."""

    def __init__(self, png: bytes, left: float = 0, top: float = 0) -> None:
        self.width, self.height, self.rows = _decode_png(png)
        self.left, self.top = left, top

    def at(self, x: float, y: float) -> tuple[int, int, int] | None:
        col, row = int(round(x - self.left)), int(round(y - self.top))
        if col < 0 or row < 0 or col >= self.width or row >= self.height:
            return None
        line = self.rows[row]
        return line[col * 3], line[col * 3 + 1], line[col * 3 + 2]


def _decode_png(data: bytes) -> tuple[int, int, list[bytes]]:
    """The width, height and RGB rows of an 8-bit, non-interlaced PNG, as Chromium writes them."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "The screenshot is not a PNG."
    offset, idat, width, height, colour = 8, b"", 0, 0, 0
    while offset < len(data):
        (length,) = struct.unpack(">I", data[offset:offset + 4])
        kind = data[offset + 4:offset + 8]
        body = data[offset + 8:offset + 8 + length]
        if kind == b"IHDR":
            width, height, depth, colour, _c, _f, interlace = struct.unpack(">IIBBBBB", body)
            assert depth == 8 and interlace == 0 and colour in (2, 6), (depth, colour, interlace)
        elif kind == b"IDAT":
            idat += body
        offset += 12 + length
    channels = 4 if colour == 6 else 3
    raw = zlib.decompress(idat)
    stride = width * channels
    rows: list[bytes] = []
    previous = bytearray(stride)
    position = 0
    for _ in range(height):
        kind = raw[position]
        line = bytearray(raw[position + 1:position + 1 + stride])
        position += 1 + stride
        for i in range(stride):
            a = line[i - channels] if i >= channels else 0
            b = previous[i]
            c = previous[i - channels] if i >= channels else 0
            if kind == 1:
                line[i] = (line[i] + a) & 0xFF
            elif kind == 2:
                line[i] = (line[i] + b) & 0xFF
            elif kind == 3:
                line[i] = (line[i] + ((a + b) >> 1)) & 0xFF
            elif kind == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 0xFF
        previous = line
        if channels == 4:
            rows.append(bytes(v for i, v in enumerate(line) if i % 4 != 3))
        else:
            rows.append(bytes(line))
    return width, height, rows
