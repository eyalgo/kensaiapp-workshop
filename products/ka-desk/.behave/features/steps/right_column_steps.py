"""The steps of the scenario in which the right column's part stands straight, facing out of the
window at every window width, while the left column keeps its turn toward the centre.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`). A
part is found by its heading, as a person reading the screen finds it, and the direction its face
points is read as `features/motion_page.py` reads it: once every transform the browser computes for
it and for each element around it is applied. No step names a module or a function of ka-desk's
code, and no step names a sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from motion_context import page, part_boxes, window_size
from motion_page import PART_HEADINGS, run_js, wait_until

SCREEN_TIMEOUT_MS = 60_000
SETTLE_SECONDS = 0.5
# The across-window part of a face that points straight out of the window is within this of zero.
STRAIGHT = 0.001


def _wait_for_parts(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: len(part_boxes(on)) == len(PART_HEADINGS),
        SCREEN_TIMEOUT_MS,
        lambda: f"The project view does not show all five parts: {sorted(part_boxes(on))}.",
    )


@when("the window is made {width:d} by {height:d} CSS pixels")
def window_made(context: Context, width: int, height: int) -> None:
    page(context).set_viewport_size({"width": width, "height": height})
    time.sleep(SETTLE_SECONDS)


@then('"{name}" faces straight out of the window, leaning sideways by no more than 0.001')
def faces_straight(context: Context, name: str) -> None:
    _wait_for_parts(context)
    time.sleep(SETTLE_SECONDS)
    found = run_js(
        page(context),
        "const section = partNamed(argument); return section ? facing(section) : null;",
        name,
    )
    assert isinstance(found, dict), f"The project view shows no part {name!r}."
    assert abs(found["x"]) <= STRAIGHT, (
        f"{name!r} does not face straight out of the window: its face leans {found['x']:.4f} sideways."
    )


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
