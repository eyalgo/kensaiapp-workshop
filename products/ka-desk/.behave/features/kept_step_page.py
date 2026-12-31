"""What the scenarios of a kept step read from ka-desk's page: what a step's stone looks like in the
scene. It defines no step.

While a project is open, ka-desk keeps the steps of the change in flight it has seen running. A step
the walk has gone past is drawn as one blue stone with no ball (the change's spec, CP-672, CP-678
and CP-684). The word is exactly `done`, so a step may name it. Every other word a step looks for is
a name the scripted server gives, or a line the product already shows.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`), and relies only on the contracts `features/steps/scene_and_frame_steps.py`
names: `data-scene`, `data-scene-object`, `data-scene-mark` and `data-scene-for` for the scene. It
names no module and no function of ka-desk's code.
"""

from __future__ import annotations

from approved_scene import INK, PRIMARY, contrast, luminance, near
from approved_scene_measures import centre, march, outlined
from approved_scene_page import objects_of, scene_objects, scene_shot
from playwright.sync_api import Page

DONE = "done"


# ---------------------------------------------------------------------------------------------
# The scene


def stones_for(on: Page, name: str) -> list[dict]:
    return [item for item in objects_of(scene_objects(on), "stone") if item["name"] == name]


def balls_for(on: Page, name: str) -> list[dict]:
    return [item for item in objects_of(scene_objects(on), "mark", "ball") if item["name"] == name]


def stone_box(stone: dict) -> dict:
    return stone["own"] if stone["own"]["width"] > 0 else stone["bare"]


def stone_fill(on: Page, stone: dict) -> tuple[int, int, int] | None:
    """The colour at the middle of a stone, drawn with every mark and plate made invisible for the
    one look."""
    shot = scene_shot(on, ("mark", "plate"))
    return shot.at(*centre(stone_box(stone)))


def light_and_ringed(on: Page, stone: dict) -> tuple[bool, tuple[int, int, int] | None]:
    """Whether a stone is light-filled with an unbroken ink ring around it, as a running stone is
    drawn (DESIGN.md `{colors.paper}` with an ink outline), and its fill."""
    shot = scene_shot(on, ("mark", "plate"))
    box = stone_box(stone)
    cx, cy = centre(box)
    fill = shot.at(cx, cy)
    if fill is None or luminance(fill) < 0.75:
        return False, fill
    for dx, dy in ((1, 0), (-1, 0), (0, -1), (0, 1), (1, -1), (-1, -1), (1, 1), (-1, 1)):
        run = march(shot, (cx, cy), (dx, dy), max(box["width"], box["height"]) * 0.75 + 8)
        if not outlined(run, lambda p: luminance(p) >= 0.75, dark=0.1):
            return False, fill
    return True, fill


def is_blue(fill: tuple[int, int, int] | None) -> bool:
    """DESIGN.md's colour for completed steps, `{colors.primary}`, and neither light nor ink."""
    return (fill is not None and near(fill, PRIMARY, 24) and not near(fill, INK, 20)
            and luminance(fill) < 0.75)


def around_contrasts(on: Page, stone: dict) -> list[tuple[tuple[int, int, int], float]]:
    """The colours the scene draws just outside a stone, to its left, right, top and bottom, each
    with the contrast the stone's fill holds against it. A point that lies inside another stone is
    left out: what lies behind a stone is the water."""
    shot = scene_shot(on, ("mark", "plate"))
    box = stone_box(stone)
    cx, cy = centre(box)
    fill = shot.at(cx, cy)
    assert fill is not None, "The stone's middle lies outside the window."
    others = [stone_box(item) for item in objects_of(scene_objects(on), "stone") if item is not stone
              and stone_box(item) != box]
    found = []
    for x, y in ((box["left"] - 3, cy), (box["right"] + 3, cy), (cx, box["top"] - 3), (cx, box["bottom"] + 3)):
        if any(o["left"] <= x <= o["right"] and o["top"] <= y <= o["bottom"] for o in others):
            continue
        colour = shot.at(x, y)
        if colour is not None:
            found.append((colour, contrast(fill, colour)))
    return found
