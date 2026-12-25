"""The steps of the scenarios in which the scene, turned toward the pointer as far as it goes, still
covers every edge of the window, so the page's own ground never shows.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
The scene is the one element of the page that carries `data-scene`, and everything it draws lies
inside that element (`steps/scene_and_frame_steps.py`). To see where the page's own ground shows, a
step paints that ground a colour the scene never draws, a pure magenta, on the page's root and its
body, whose grounds lie behind the scene, and hides everything of the page that is not the scene and
not one of its ancestors. Then it reads, from a screenshot, the colour of every pixel along the window's four
edges: a pixel that shows the magenta shows the page's ground, and every other shows the scene.

How far the scene is turned is read as `features/motion_page.py` reads it. No step names a module
or a function of ka-desk's code, and no step names a sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from motion_page import scene_facings, turn_from
from playwright.sync_api import Page
from screen_pixels import strip

SCREEN_TIMEOUT_MS = 60_000
TURN_SETTLE_SECONDS = 1.0
GROUND = (255, 0, 255)
# A pixel this close to the magenta, summed over its three channels, shows the page's ground.
GROUND_NEAR = 60
# The turn the pointer at a corner gives, with room for the pointer standing a pixel inside it.
CORNER_TURN_DEGREES = 6.0

_PAINT_GROUND_JS = """() => {
    const scene = document.querySelector('[data-scene]');
    if (!scene) return false;
    const ancestors = new Set();
    for (let node = scene.parentElement; node; node = node.parentElement) ancestors.add(node);
    for (const node of [document.documentElement, document.body]) {
        node.style.setProperty('background', 'rgb(255, 0, 255)', 'important');
    }
    for (const node of ancestors) {
        for (const child of node.children) {
            if (child === scene || ancestors.has(child)) continue;
            child.style.setProperty('visibility', 'hidden', 'important');
        }
    }
    return true;
}"""


def page(context: Context) -> Page:
    desk = getattr(context, "desk", None)
    assert desk is not None and desk.page is not None, "ka-desk is not open."
    return desk.page


def window_size(on: Page) -> dict:
    return on.evaluate("() => ({width: innerWidth, height: innerHeight})")


def _corner(name: str, size: dict) -> tuple[float, float]:
    w, h = size["width"], size["height"]
    corners = {
        "top-left": (1, 1),
        "top-right": (w - 2, 1),
        "bottom-right": (w - 2, h - 2),
        "bottom-left": (1, h - 2),
    }
    assert name in corners, name
    return corners[name]


@when("the owner rests the pointer at the window's centre, and the scene has had 1 second to settle unturned")
def pointer_at_centre(context: Context) -> None:
    on = page(context)
    deadline = time.monotonic() + SCREEN_TIMEOUT_MS / 1000
    while on.evaluate("() => !document.querySelector('[data-scene]')"):
        assert time.monotonic() < deadline, "No scene is drawn."
        time.sleep(0.2)
    size = window_size(on)
    on.mouse.move(size["width"] / 2, size["height"] / 2, steps=4)
    time.sleep(TURN_SETTLE_SECONDS)
    context.edge_rest_facings = scene_facings(on)
    assert context.edge_rest_facings, "Neither the sky, the horizon nor the water is drawn."
    painted = on.evaluate(_PAINT_GROUND_JS)
    assert painted, "No scene is drawn."


@when("the owner moves the pointer to the window's {corner} corner, and the turn has had 1 second to settle")
def pointer_at_corner(context: Context, corner: str) -> None:
    on = page(context)
    x, y = _corner(corner, window_size(on))
    on.mouse.move(x, y, steps=6)
    time.sleep(TURN_SETTLE_SECONDS)
    turns = turn_from(context.edge_rest_facings, scene_facings(on))
    full = [
        kind
        for kind, (about_y, about_x) in turns.items()
        if abs(about_y) >= CORNER_TURN_DEGREES and abs(about_x) >= CORNER_TURN_DEGREES
    ]
    assert full, f"The scene is not turned toward the {corner} corner as far as it goes: {turns} degrees."


@then("the scene covers every point of the window's four edges, and the page's own ground shows at none")
def edges_covered(context: Context) -> None:
    on = page(context)
    size = window_size(on)
    w, h = size["width"], size["height"]
    strips = {
        "top": (0, 0, w, 1),
        "bottom": (0, h - 1, w, 1),
        "left": (0, 0, 1, h),
        "right": (w - 1, 0, 1, h),
    }
    showing: dict[str, list[tuple[int, int]]] = {}
    for edge, (x, y, width, height) in strips.items():
        picture, scale = strip(on, x, y, width, height)
        for px, py, colour in picture.pixels():
            if sum(abs(a - b) for a, b in zip(colour, GROUND)) <= GROUND_NEAR:
                showing.setdefault(edge, []).append((round(x + px / scale), round(y + py / scale)))
    summary = {
        edge: f"{len(points)} pixels, from {points[0]} to {points[-1]}" for edge, points in showing.items()
    }
    assert not showing, f"The page's own ground shows at the window's edges: {summary}"
