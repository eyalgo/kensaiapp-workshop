"""The colours the browser draws on the screen, read from a screenshot of a strip of the window.

Playwright gives a screenshot as a PNG. This folder's Python setup carries no image library, so the
PNG is read here with the standard library alone: an 8-bit, non-interlaced image in RGB or RGBA,
which is what Chromium's screenshots are. Every colour is what the window shows, as the browser
composites it, so a scenario that reads one sees what a person looking at the screen sees.
"""

from __future__ import annotations

import struct
import zlib

from playwright.sync_api import Page

_SIGNATURE = b"\x89PNG\r\n\x1a\n"


class Picture:
    """A screenshot's pixels, row by row, each pixel an (r, g, b) triple."""

    def __init__(self, width: int, height: int, rows: list[bytes], channels: int) -> None:
        self.width = width
        self.height = height
        self._rows = rows
        self._channels = channels

    def at(self, x: int, y: int) -> tuple[int, int, int]:
        row = self._rows[y]
        start = x * self._channels
        return row[start], row[start + 1], row[start + 2]

    def pixels(self) -> list[tuple[int, int, tuple[int, int, int]]]:
        return [(x, y, self.at(x, y)) for y in range(self.height) for x in range(self.width)]


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def read_png(data: bytes) -> Picture:
    assert data[:8] == _SIGNATURE, "The screenshot is not a PNG."
    at = 8
    width = height = 0
    colour_type = bit_depth = interlace = 0
    compressed = bytearray()
    while at < len(data):
        (length,) = struct.unpack(">I", data[at : at + 4])
        kind = data[at + 4 : at + 8]
        body = data[at + 8 : at + 8 + length]
        at += 12 + length
        if kind == b"IHDR":
            width, height, bit_depth, colour_type, _c, _f, interlace = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            compressed.extend(body)
        elif kind == b"IEND":
            break
    assert bit_depth == 8 and interlace == 0 and colour_type in (2, 6), (
        f"The screenshot is a PNG this reader does not read: depth {bit_depth}, colour type "
        f"{colour_type}, interlace {interlace}."
    )
    channels = 3 if colour_type == 2 else 4
    stride = width * channels
    raw = zlib.decompress(bytes(compressed))
    rows: list[bytes] = []
    previous = bytearray(stride)
    at = 0
    for _ in range(height):
        kind = raw[at]
        line = bytearray(raw[at + 1 : at + 1 + stride])
        at += 1 + stride
        for i in range(stride):
            left = line[i - channels] if i >= channels else 0
            up = previous[i]
            corner = previous[i - channels] if i >= channels else 0
            if kind == 1:
                line[i] = (line[i] + left) & 0xFF
            elif kind == 2:
                line[i] = (line[i] + up) & 0xFF
            elif kind == 3:
                line[i] = (line[i] + ((left + up) >> 1)) & 0xFF
            elif kind == 4:
                line[i] = (line[i] + _paeth(left, up, corner)) & 0xFF
        rows.append(bytes(line))
        previous = line
    return Picture(width, height, rows, channels)


def strip(on: Page, x: float, y: float, width: float, height: float) -> tuple[Picture, float]:
    """A screenshot of one strip of the window, in CSS pixels, and how many of the picture's pixels
    stand for one CSS pixel."""
    data = on.screenshot(clip={"x": x, "y": y, "width": width, "height": height}, type="png")
    picture = read_png(data)
    return picture, picture.width / width


def luminance(colour: tuple[float, float, float]) -> float:
    """WCAG 2.2's relative luminance of an sRGB colour given as 0–255 channels."""

    def channel(value: float) -> float:
        c = value / 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    r, g, b = colour
    return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)


def contrast(first: tuple[float, float, float], second: tuple[float, float, float]) -> float:
    """WCAG 2.2's contrast ratio of two colours."""
    a, b = luminance(first), luminance(second)
    light, dark = max(a, b), min(a, b)
    return (light + 0.05) / (dark + 0.05)
