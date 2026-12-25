"""The steps of the scenarios in which the header draws no ground of its own, so the scene's sky, or
on a screen with no scene the window's sky ground, shows behind it up to the window's top edge,
and every word in it stands on a plate.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
What a ground, a plate and a header text are, as a step reads them from what the browser draws, is
`features/header_plates.py`'s. No step names a module or a function of ka-desk's code, and no step
names a sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then
from behave.runner import Context
from header_plates import (
    PALETTE,
    SCREEN_TIMEOUT_MS,
    SETTLE_SECONDS,
    banner,
    header_offences,
    page,
    run_js,
    words_off_plates,
)
from playwright.sync_api import Page, expect


@then("the header and every element in it that is not a plate draw no ground")
def header_draws_no_ground(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    time.sleep(SETTLE_SECONDS)
    wrong = header_offences(on)
    assert not wrong, f"The header draws a ground of its own: {wrong}"


@then("every word in the header stands on a plate inside the header, with no character drawn between plates")
def words_on_plates(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    wrong = words_off_plates(on)
    assert not wrong, f"Not every word in the header stands on a plate: {wrong}"


# Along the window's top edge, every point that no plate covers: each element the browser stacks
# there, from the front, until the page's body or root, must draw no ground.
_TOP_EDGE_JS = """
const h = header();
if (!h) return {wrong: ['the page has no header'], checked: 0};
const wrong = [];
let checked = 0;
const y = 1;
for (let x = 2; x < innerWidth - 1; x += 8) {
  const stack = document.elementsFromPoint(x, y);
  let covered = false;
  for (const el of stack) {
    if (el === document.body || el === document.documentElement) break;
    if (plateAround(el)) { covered = true; break; }
    if (drawsGround(el)) { wrong.push(`at (${x}, ${y}) ${describe(el)} draws ${getComputedStyle(el).backgroundColor}`); covered = true; break; }
  }
  if (!covered) checked += 1;
}
const hb = h.getBoundingClientRect();
return {wrong, checked, headerTop: hb.top,
        body: getComputedStyle(document.body).backgroundColor,
        html: getComputedStyle(document.documentElement).backgroundColor};
"""


def _top_edge(on: Page) -> dict:
    found = run_js(on, _TOP_EDGE_JS)
    assert isinstance(found, dict)
    assert found["headerTop"] <= 0.5, f"The header's top is at {found['headerTop']}, not the window's top edge."
    assert not found["wrong"], (
        f"Something between the header and what lies behind it draws a ground at the window's top "
        f"edge: {found['wrong'][:6]}"
    )
    assert found["checked"] > 0, "No point of the window's top edge behind the header lies between plates."
    return found


@then("the scene's sky shows behind the header up to the window's top edge, with nothing drawing a ground between them")
def scene_behind_header(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    time.sleep(SETTLE_SECONDS)
    _top_edge(on)
    sky = on.evaluate(
        """() => {
            const scene = document.querySelector('[data-scene]');
            if (!scene) return null;
            const sky = scene.querySelector('[data-scene-object="sky"]');
            if (!sky || !sky.checkVisibility({opacityProperty: true, visibilityProperty: true})) return {missing: true};
            const r = sky.getBoundingClientRect();
            return {left: r.left, top: r.top, right: r.right, width: innerWidth};
        }"""
    )
    assert sky is not None, "No scene is drawn."
    assert not sky.get("missing"), "The scene draws no sky."
    assert sky["top"] <= 0.5 and sky["left"] <= 0.5 and sky["right"] >= sky["width"] - 0.5, (
        f"The scene's sky does not reach the window's top edge across its width: it spans "
        f"{sky['left']} to {sky['right']}, from {sky['top']} down."
    )


@then("the window's sky ground shows behind the header up to the window's top edge, with nothing drawing a ground between them")
def sky_ground_behind_header(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    time.sleep(SETTLE_SECONDS)
    found = _top_edge(on)
    grounds = [found["body"], found["html"]]
    sky = "rgb({}, {}, {})".format(*PALETTE["sky"])
    assert sky in grounds, f"The window's ground is {grounds}, not the sky {sky}."
