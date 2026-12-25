"""The steps of the scenarios in which the header wraps with every plate whole and uncut, every word
in it holds its contrast against its own plate, and every plate's outline holds its contrast
against what the window draws around it, with the scene moving and turned behind it.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
What a ground, a plate and a header text are is `features/header_plates.py`'s. The colours around
a plate are read from a screenshot of the window taken with the header hidden, so each pixel is
what lies behind the header there (`features/screen_pixels.py`). No step names a module or a
function of ka-desk's code, and no step names a sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then
from behave.runner import Context
from header_plates import INK, SCREEN_TIMEOUT_MS, SETTLE_SECONDS, banner, page, run_js, window_size
from playwright.sync_api import Page, expect
from screen_pixels import contrast, strip

TURN_SETTLE_SECONDS = 1.0
# How far around a plate's edge the colours behind it are read: from just inside its outline to
# past where a focus ring, 2px out and 3px wide, ends.
BAND_INSIDE_PX = 2
BAND_OUTSIDE_PX = 8
SAMPLES_PER_POSE = 3
SAMPLE_GAP_SECONDS = 0.7
_HIDE_HEADER = "header, [role=banner] { visibility: hidden !important; }"


@then("every plate in the header is drawn as one box, on one row, and every line of its words lies inside it, uncut")
def plates_whole(context: Context) -> None:
    on = page(context)
    time.sleep(SETTLE_SECONDS)
    found = run_js(
        on,
        """
        const h = header();
        if (!h) return {wrong: ['the page has no header'], plates: 0};
        const wrong = [];
        let plates = 0;
        for (const el of h.querySelectorAll('*')) {
          if (!isPlate(el) || !el.checkVisibility({opacityProperty: true, visibilityProperty: true})) continue;
          plates += 1;
          const boxes = el.getClientRects();
          const box = rect(el.getBoundingClientRect());
          if (boxes.length !== 1) wrong.push(`${describe(el)} is drawn in ${boxes.length} boxes`);
          if (box.left < -0.5 || box.right > innerWidth + 0.5) wrong.push(`${describe(el)} spans ${box.left} to ${box.right}, outside the window`);
          if (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1) wrong.push(`${describe(el)} cuts its words`);
          for (const t of headerTexts()) {
            if (!el.contains(t.el) || plateAround(t.el) !== el) continue;
            for (const line of t.rects) if (!inside(line, box)) wrong.push(`a line of "${t.text}" lies outside ${describe(el)}`);
          }
        }
        return {wrong, plates};
        """,
    )
    assert isinstance(found, dict)
    assert found["plates"] > 0, "The header holds no plate."
    assert not found["wrong"], f"Not every plate in the header is whole: {found['wrong'][:6]}"


@then("every word and control of the header lies inside the window's width, uncut")
def header_uncut(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    time.sleep(SETTLE_SECONDS)
    found = run_js(
        on,
        """
        const h = header();
        if (!h) return ['the page has no header'];
        const wrong = [];
        for (const t of headerTexts()) {
          for (const line of t.rects) {
            if (line.left < -0.5 || line.right > innerWidth + 0.5) wrong.push(`"${t.text}" spans ${line.left} to ${line.right}`);
          }
        }
        for (const el of h.querySelectorAll('button, [role=button], a[href]')) {
          const r = el.getBoundingClientRect();
          if (r.width > 0 && (r.left < -0.5 || r.right > innerWidth + 0.5)) wrong.push(`${describe(el)} spans ${r.left} to ${r.right}`);
        }
        for (const el of [h, ...h.querySelectorAll('*')]) {
          const style = getComputedStyle(el);
          if (style.overflowX === 'visible' && style.overflowY === 'visible') continue;
          if (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1) wrong.push(`${describe(el)} cuts what it holds`);
        }
        return wrong;
        """,
    )
    assert not found, f"The header does not lie whole inside the window's width: {found}"


@then("every header text has a contrast of at least 4.5 to 1 against its own plate's ground")
def text_contrast(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    time.sleep(SETTLE_SECONDS)
    found = run_js(
        on,
        """
        return headerTexts().map((t) => {
          const ground = groundOf(t.el);
          return {text: t.text, plate: !!ground && isPlate(ground), where: describe(ground),
                  colour: colourOf(getComputedStyle(t.el).color),
                  ground: ground ? colourOf(getComputedStyle(ground).backgroundColor) : null};
        });
        """,
    )
    assert isinstance(found, list) and found, "The header draws no words."
    wrong = []
    for item in found:
        if not item["plate"]:
            wrong.append(f'"{item["text"]}" stands on {item["where"]}, not on a plate')
            continue
        c, g = item["colour"], item["ground"]
        ratio = contrast((c["r"], c["g"], c["b"]), (g["r"], g["g"], g["b"]))
        if ratio < 4.5:
            wrong.append(f'"{item["text"]}" is {ratio:.2f} to 1 against its plate')
    assert not wrong, f"Not every header text holds 4.5 to 1 against its own plate: {wrong}"


def _plate_boxes(on: Page) -> list[dict]:
    return run_js(  # type: ignore[return-value]
        on,
        """
        const h = header();
        if (!h) return [];
        return [...h.querySelectorAll('*')]
          .filter((el) => isPlate(el) && el.checkVisibility({opacityProperty: true, visibilityProperty: true}))
          .map((el) => ({what: describe(el), box: rect(el.getBoundingClientRect())}));
        """,
    )


def _in_band(box: dict, x: float, y: float) -> bool:
    out = BAND_OUTSIDE_PX
    if x < box["left"] - out or x > box["right"] + out or y < box["top"] - out or y > box["bottom"] + out:
        return False
    within = BAND_INSIDE_PX
    return not (box["left"] + within < x < box["right"] - within and box["top"] + within < y < box["bottom"] - within)


def _outline_contrasts(on: Page) -> list[str]:
    """For every plate in the header, the colours the window draws around its edge with the header
    hidden, each set against the outline's ink. Returns what falls below 3 to 1."""
    plates = _plate_boxes(on)
    assert plates, "The header holds no plate."
    size = window_size(on)
    left = max(0.0, min(p["box"]["left"] for p in plates) - BAND_OUTSIDE_PX)
    top = max(0.0, min(p["box"]["top"] for p in plates) - BAND_OUTSIDE_PX)
    right = min(float(size["width"]), max(p["box"]["right"] for p in plates) + BAND_OUTSIDE_PX)
    bottom = min(float(size["height"]), max(p["box"]["bottom"] for p in plates) + BAND_OUTSIDE_PX)
    handle = on.add_style_tag(content=_HIDE_HEADER)
    try:
        picture, scale = strip(on, left, top, right - left, bottom - top)
    finally:
        handle.evaluate("(el) => el.remove()")
    wrong = []
    for plate in plates:
        lowest = None
        for px, py, colour in picture.pixels():
            x, y = left + (px + 0.5) / scale, top + (py + 0.5) / scale
            if not _in_band(plate["box"], x, y):
                continue
            ratio = contrast(INK, colour)
            if lowest is None or ratio < lowest[0]:
                lowest = (ratio, colour, round(x), round(y))
        if lowest is not None and lowest[0] < 3:
            wrong.append(f"{plate['what']}: ink is {lowest[0]:.2f} to 1 against rgb{lowest[1]} at {lowest[2:]}")
    return wrong


def _sampled(on: Page) -> list[str]:
    wrong = []
    for index in range(SAMPLES_PER_POSE):
        if index:
            time.sleep(SAMPLE_GAP_SECONDS)
        wrong.extend(_outline_contrasts(on))
    return wrong


@then("every plate's outline in the header holds at least 3 to 1 against every colour drawn around it")
def outline_contrast(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    time.sleep(SETTLE_SECONDS)
    wrong = _sampled(on)
    assert not wrong, f"A plate's outline falls below 3 to 1: {wrong[:6]}"


@then(
    "every plate's outline in the header holds at least 3 to 1 against every colour drawn around it, "
    "at rest and with the pointer at each of the window's four corners, while the scene moves"
)
def outline_contrast_turned(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    size = window_size(on)
    w, h = size["width"], size["height"]
    poses = {
        "at rest, the pointer at the window's centre": (w / 2, h / 2),
        "the pointer at the top-left corner": (1, 1),
        "the pointer at the top-right corner": (w - 2, 1),
        "the pointer at the bottom-right corner": (w - 2, h - 2),
        "the pointer at the bottom-left corner": (1, h - 2),
    }
    wrong = []
    for pose, (x, y) in poses.items():
        on.mouse.move(x, y, steps=6)
        time.sleep(TURN_SETTLE_SECONDS)
        wrong.extend(f"{pose}: {item}" for item in _sampled(on))
    assert not wrong, f"A plate's outline falls below 3 to 1: {wrong[:6]}"
