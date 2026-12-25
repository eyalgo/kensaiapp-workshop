"""The steps of the scenarios in which the header's product name stands on its paper plate, the
state on a chip its meaning picks, and the change mark, "Old", "Motion paused" and "Motion reduced
by macOS" each on a plain chip of their own, in the order they always stood.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
What a ground, a plate and a header text are, as a step reads them from what the browser draws, is
`features/header_plates.py`'s. No step names a module or a function of ka-desk's code, and no step
names a sentence of the change's text.
"""

from __future__ import annotations

from behave import then
from behave.runner import Context
from change_marks import AGE
from header_plates import (
    MARK_JS,
    PAUSE_MOTION,
    chip_faults,
    colour_text,
    first_family,
    page,
    run_js,
    same,
    wait_for_plate,
)
from playwright.sync_api import Page


@then(
    '"KensaiApp" stands on the product-name plate: a paper ground, ink words in 18px bold Space '
    "Grotesk, 9px corners, 9px by 14px padding and the ink outline"
)
def product_name_plate(context: Context) -> None:
    found = wait_for_plate(page(context), "KensaiApp")
    wrong = []
    if found["words"] != "KensaiApp":
        wrong.append(f'its plate holds "{found["words"]}", not "KensaiApp" alone')
    if not same(found["ground"], "paper"):
        wrong.append(f"its ground is {colour_text(found['ground'])}, not paper")
    if not same(found["colour"], "ink"):
        wrong.append(f"its words are {colour_text(found['colour'])}, not ink")
    if first_family(found["family"]) != "Space Grotesk":
        wrong.append(f"its type is {found['family']}, not Space Grotesk's stack")
    if abs(found["size"] - 18) > 0.1 or found["weight"] != 700 or abs(found["lineHeight"] - 21.6) > 0.2:
        wrong.append(f"its type is {found['size']}px at weight {found['weight']}, line {found['lineHeight']}px")
    if any(abs(r - 9) > 0.1 for r in found["radius"]):
        wrong.append(f"its corners are {found['radius']}, not 9px")
    top, right, bottom, left = found["padding"]
    if abs(top - 9) > 0.1 or abs(bottom - 9) > 0.1 or abs(left - 14) > 0.1 or abs(right - 14) > 0.1:
        wrong.append(f"its padding is {found['padding']}, not 9px by 14px")
    assert not wrong, f'"KensaiApp" is not on the product-name plate: {wrong}'


@then(
    'the header\'s state "{state}" stands on a chip of its own, a pill with a {ground} ground and '
    "{colour} words at weight {weight:d}, the 12px Inter type, 3px by 9px padding and the ink outline"
)
def state_chip(context: Context, state: str, ground: str, colour: str, weight: int) -> None:
    found = wait_for_plate(page(context), state)
    wrong = chip_faults(found, state, ground, colour, weight)
    assert not wrong, f'The header\'s state "{state}" is not on its chip: {wrong}'


@then(
    'the header\'s words "{words}" stand on a chip of their own, a pill with a {ground} ground and '
    "{colour} words, the 12px Inter type, 3px by 9px padding and the ink outline"
)
def words_chip(context: Context, words: str, ground: str, colour: str) -> None:
    found = wait_for_plate(page(context), words)
    wrong = chip_faults(found, words, ground, colour, None)
    assert not wrong, f'The header\'s words "{words}" are not on their chip: {wrong}'


@then(
    "the header's mark stands on a chip of its own, apart from the state's, a pill with a white "
    "ground and muted words, the 12px Inter type, 3px by 9px padding and the ink outline"
)
def mark_chip(context: Context) -> None:
    found = run_js(
        page(context),
        MARK_JS
        + """
        const el = markIn(header());
        if (!el) return {missing: 'the header carries no mark'};
        const ground = groundOf(el);
        if (!ground || !isPlate(ground)) return {missing: `the mark stands on ${describe(ground)}, not on a plate`};
        const g = getComputedStyle(ground), w = getComputedStyle(el);
        return {
          words: textJoined(ground), mark: textJoined(el),
          box: rect(ground.getBoundingClientRect()),
          ground: colourOf(g.backgroundColor), colour: colourOf(w.color),
          family: w.fontFamily, size: parseFloat(w.fontSize), weight: Number(w.fontWeight),
          radius: ['borderTopLeftRadius', 'borderTopRightRadius', 'borderBottomRightRadius', 'borderBottomLeftRadius'].map((k) => parseFloat(g[k])),
          padding: ['paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft'].map((k) => parseFloat(g[k])),
          wordsInside: inside(wordsBox(el), rect(ground.getBoundingClientRect())),
        };
        """,
        {"age": AGE},
    )
    assert isinstance(found, dict)
    assert "missing" not in found, found["missing"]
    wrong = chip_faults(found, found["mark"], "white", "muted", None)
    assert not wrong, f"The header's mark is not on a chip of its own: {wrong}"


def _order(on: Page, first: str, second: str) -> int:
    """Negative when the plate of `first` comes before that of `second` in the page."""
    return run_js(  # type: ignore[return-value]
        on,
        """
        const plateFor = (words) => {
          const el = textElement(words);
          return el ? plateAround(el) || el : null;
        };
        const a = plateFor(argument[0]), b = plateFor(argument[1]);
        if (!a || !b) return 0;
        return a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1;
        """,
        [first, second],
    )


@then('the chip "{later}" comes after the chip of the header\'s state "{state}"')
def chip_after_state(context: Context, later: str, state: str) -> None:
    assert _order(page(context), state, later) < 0, f'The chip "{later}" does not come after the state "{state}".'


@then('the chips "{first}" and "{second}" both stand before the "Pause motion" control')
def chips_before_pause(context: Context, first: str, second: str) -> None:
    on = page(context)
    for words in (first, second):
        assert _order(on, words, PAUSE_MOTION) < 0, f'"{words}" does not stand before "{PAUSE_MOTION}".'
