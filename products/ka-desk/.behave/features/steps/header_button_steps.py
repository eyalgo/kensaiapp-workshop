"""The steps of the scenarios in which the header's instance, project and "Pause motion" stay the
ordinary buttons they are, and Tab reaches them in the order it always did.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`). A
button is found in the header by its name, as a person reading the screen finds it, and its look is
read from the colours, borders and shadow the browser computes for it. No step names a module or a
function of ka-desk's code, and no step names a sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from header_plates import PALETTE, PAUSE_MOTION, SCREEN_TIMEOUT_MS, SETTLE_SECONDS, banner, header_button, page
from playwright.sync_api import Page, expect

TAB_LIMIT = 120


def _button_look(on: Page, name: str) -> dict:
    control = header_button(on, name)
    expect(control).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    return control.evaluate(
        """(el) => {
            const s = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            return {background: s.backgroundColor, color: s.color,
                    borders: ['Top', 'Right', 'Bottom', 'Left'].map((k) => [s[`border${k}Style`], parseFloat(s[`border${k}Width`]), s[`border${k}Color`]]),
                    radius: ['borderTopLeftRadius', 'borderTopRightRadius', 'borderBottomRightRadius', 'borderBottomLeftRadius'].map((k) => parseFloat(s[k])),
                    width: r.width, height: r.height, shadow: s.boxShadow, transform: s.transform};
        }"""
    )


def _rgb(name: str) -> str:
    return "rgb({}, {}, {})".format(*PALETTE[name])


@then(
    'the instance button "{instance}", the project button "{project}" and the "Pause motion" control '
    "are each a paper button with ink words, the ink outline, 9px corners, at least 44 by 44 CSS "
    "pixels and a hard 3px ink shadow"
)
def buttons_kept(context: Context, instance: str, project: str) -> None:
    on = page(context)
    wrong = []
    for name in (instance, project, PAUSE_MOTION):
        look = _button_look(on, name)
        if look["background"] != _rgb("paper") or look["color"] != _rgb("ink"):
            wrong.append(f"{name}: {look['background']} ground, {look['color']} words")
        for style, width, colour in look["borders"]:
            if style != "solid" or not 1 <= width <= 2 or colour != _rgb("ink"):
                wrong.append(f"{name}: a {style} {width}px {colour} border")
                break
        if any(abs(r - 9) > 0.1 for r in look["radius"]):
            wrong.append(f"{name}: corners {look['radius']}")
        if look["width"] < 44 or look["height"] < 44:
            wrong.append(f"{name}: {look['width']} by {look['height']}")
        if look["shadow"] != f"{_rgb('ink')} 3px 3px 0px 0px":
            wrong.append(f"{name}: shadow {look['shadow']}")
    assert not wrong, f"Not every header button is the ordinary button: {wrong}"


@when('the pointer rests on the project button "{project}"')
def hover_project(context: Context, project: str) -> None:
    header_button(page(context), project).hover()
    time.sleep(SETTLE_SECONDS)


@then('the project button "{project}" takes the finish ground with ink words')
def hovered_project(context: Context, project: str) -> None:
    look = _button_look(page(context), project)
    assert look["background"] == _rgb("finish") and look["color"] == _rgb("ink"), (
        f"The hovered project button draws {look['background']} with {look['color']} words."
    )


@when('the owner holds the project button "{project}" pressed')
def hold_project(context: Context, project: str) -> None:
    on = page(context)
    found = header_button(on, project).bounding_box()
    assert found is not None, "The project button has no box on the screen."
    on.mouse.move(found["x"] + found["width"] / 2, found["y"] + found["height"] / 2)
    on.mouse.down()
    time.sleep(SETTLE_SECONDS)


@then('the project button "{project}" moves 2px down and right and its shadow drops to 1px')
def pressed_project(context: Context, project: str) -> None:
    look = _button_look(page(context), project)
    assert look["transform"] == "matrix(1, 0, 0, 1, 2, 2)", f"The pressed button's transform is {look['transform']}."
    assert look["shadow"] == f"{_rgb('ink')} 1px 1px 0px 0px", f"The pressed button's shadow is {look['shadow']}."


@when("the owner releases it")
def release(context: Context) -> None:
    page(context).mouse.up()


@then("pressing Tab through the whole page reaches the header's controls in this order, the last of them the header's last control")
def header_tab_order(context: Context) -> None:
    on = page(context)
    expect(banner(on)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    wanted = [row["control"] for row in context.table]  # type: ignore[union-attr]
    stops = []
    for _ in range(TAB_LIMIT):
        on.keyboard.press("Tab")
        stops.append(
            on.evaluate(
                """() => {
                    const el = document.activeElement;
                    const h = document.querySelector('header, [role=banner]');
                    if (!el || el === document.body || !h || !h.contains(el)) return null;
                    return (el.getAttribute('aria-label') || el.textContent || '').replace(/\\s+/g, ' ').trim();
                }"""
            )
        )
    runs: list[list[str]] = []
    current: list[str] = []
    for index, stop in enumerate(stops):
        if stop is not None:
            current.append(stop)
        else:
            if current and index - len(current) > 0:
                runs.append(current)
            current = []
    assert runs, f"Tab never passed through the header from outside it: {stops[:40]}"
    run = runs[0]
    matches = len(run) == len(wanted) and all(want in got for want, got in zip(wanted, run))
    assert matches, f"Tab reached the header's controls as {run}, not {wanted}."
