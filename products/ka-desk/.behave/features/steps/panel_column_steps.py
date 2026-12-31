"""The steps of the scenarios in which both panel columns stand straight, facing out of the window at
every window width, with the columns at the window's outer edges and the landscape between them.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`). A
part is found by its heading, as a person reading the screen finds it, and measured where the
browser draws it. The direction its face points is read as `features/motion_page.py` reads it: once
every transform the browser computes for it and for each element around it is applied. A part faces
straight out of the window when that direction leans sideways by less than 0.001 and up or down by
less than 0.001. No step names a module or a function of ka-desk's code, and no step names a
sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from motion_context import page, part_boxes, window_size
from motion_page import PART_HEADINGS, run_js, wait_until

SCREEN_TIMEOUT_MS = 60_000
SETTLE_SECONDS = 0.5
# A face that leans sideways and up or down by less than this faces straight out of the window.
STRAIGHT = 0.001


def _wait_for_parts(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: len(part_boxes(on)) == len(PART_HEADINGS),
        SCREEN_TIMEOUT_MS,
        lambda: f"The project view does not show all four parts: {sorted(part_boxes(on))}.",
    )


def _facings(context: Context) -> dict[str, dict]:
    """Where each part's face points, once the parts are shown and have settled."""
    _wait_for_parts(context)
    time.sleep(SETTLE_SECONDS)
    return run_js(  # type: ignore[return-value]
        page(context),
        """
        const found = {};
        for (const name of HEADINGS) {
          const section = partNamed(name);
          if (section) found[name] = facing(section);
        }
        return found;
        """,
    )


def _leaning(facings: dict[str, dict], names: list[str]) -> dict[str, tuple[float, float]]:
    """The parts among `names` whose face leans sideways or up or down by STRAIGHT or more."""
    return {
        name: (round(facings[name]["x"], 4), round(facings[name]["y"], 4))
        for name in names
        if abs(facings[name]["x"]) >= STRAIGHT or abs(facings[name]["y"]) >= STRAIGHT
    }


@when("the window is made {width:d} by {height:d} CSS pixels")
def window_made(context: Context, width: int, height: int) -> None:
    page(context).set_viewport_size({"width": width, "height": height})
    time.sleep(SETTLE_SECONDS)


@then(
    "these parts each face straight out of the window, leaning sideways and up or down by less than 0.001"
)
def these_face_straight(context: Context) -> None:
    assert context.table is not None
    names = [row["part"] for row in context.table]
    leaning = _leaning(_facings(context), names)
    assert not leaning, (
        f"These parts do not face straight out of the window (sideways, up or down): {leaning}"
    )


@then("every part faces straight out of the window, leaning sideways and up or down by less than 0.001")
def every_part_faces_straight(context: Context) -> None:
    facings = _facings(context)
    leaning = _leaning(facings, list(facings))
    assert not leaning, (
        f"These parts do not face straight out of the window (sideways, up or down): {leaning}"
    )


@then("every part leans up or down by less than 0.001")
def no_part_tilts(context: Context) -> None:
    tilted = {
        name: round(found["y"], 4)
        for name, found in _facings(context).items()
        if abs(found["y"]) >= STRAIGHT
    }
    assert not tilted, f"These parts lean up or down: {tilted}"


@then(
    '"{name}" stands at the window\'s right edge with the same margin as "{left}" at its left edge, '
    "within 1 CSS pixel"
)
def same_margin(context: Context, name: str, left: str) -> None:
    _wait_for_parts(context)
    on = page(context)
    boxes = part_boxes(on)
    right_margin = window_size(on)["width"] - boxes[name]["right"]
    left_margin = boxes[left]["left"]
    assert abs(right_margin - left_margin) <= 1, (
        f"{name!r} stands {right_margin} CSS pixels from the window's right edge, and {left!r} "
        f"{left_margin} from its left edge."
    )


@then("the left column's parts have their left edges level within 0.5 CSS pixel")
def left_edges_level(context: Context) -> None:
    _wait_for_parts(context)
    boxes = part_boxes(page(context))
    lefts = {name: boxes[name]["left"] for name in context.left_parts}
    assert max(lefts.values()) - min(lefts.values()) <= 0.5, (
        f"The left column's parts do not have their left edges level within 0.5 CSS pixel: {lefts}"
    )


@then("the gap between the two columns is wider than the left column's margin from the window's left edge")
def gap_wider_than_margin(context: Context) -> None:
    _wait_for_parts(context)
    boxes = part_boxes(page(context))
    margin = min(boxes[name]["left"] for name in context.left_parts)
    gap = boxes["Where the project stands"]["left"] - max(boxes[name]["right"] for name in context.left_parts)
    assert gap > margin, (
        f"The gap between the columns, {gap} CSS pixels, is not wider than the left column's margin "
        f"from the window's left edge, {margin}."
    )
