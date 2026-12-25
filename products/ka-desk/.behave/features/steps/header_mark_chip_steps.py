"""The steps of the scenarios in which the header's newly shown change mark rises with its own
chip, its words never leaving the chip, or with motion stopped appears at once at rest, while the
chip of the header's state stays still.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`). In
every frame the browser draws, a step notes where the mark's words lie, the ground they stand on,
whether that ground is a plate holding the mark's words alone, and where the state's chip stands.
What a ground and a plate are is `features/header_plates.py`'s. No step names a module or a
function of ka-desk's code, and no step names a sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from change_marks import AGE
from header_plates import COMMON_JS, MARK_JS, page

WATCH_SECONDS = 6.0
AFTER_SECONDS = 1.5

_WATCH_JS = (
    "(argument) => {"
    + COMMON_JS
    + MARK_JS
    + """
    window.__kaDeskPlateFrames = [];
    window.__kaDeskPlateStop = false;
    const until = performance.now() + argument.seconds * 1000;
    const frame = () => {
      const h = header();
      const seen = {t: performance.now(), mark: null, state: null};
      const el = markIn(h);
      if (el) {
        const g = groundOf(el);
        seen.mark = {text: textJoined(el), words: wordsBox(el),
                     ground: g ? rect(g.getBoundingClientRect()) : null,
                     plate: !!g && isPlate(g), own: !!g && textJoined(g) === textJoined(el)};
      }
      const s = textElement(argument.state);
      if (s) {
        const g = groundOf(s);
        seen.state = {ground: g ? rect(g.getBoundingClientRect()) : null, plate: !!g && isPlate(g)};
      }
      window.__kaDeskPlateFrames.push(seen);
      if (!window.__kaDeskPlateStop && performance.now() < until) requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
    return true;
}"""
)


@when('the header\'s plates are watched in every frame, with its state words "{state}"')
def watch_plates(context: Context, state: str) -> None:
    context.plate_frames = None
    page(context).evaluate(_WATCH_JS, {"age": AGE, "state": state, "seconds": WATCH_SECONDS})


def _plate_frames(context: Context) -> list[dict]:
    on = page(context)
    if context.plate_frames is None:
        deadline = time.monotonic() + WATCH_SECONDS + 5
        while True:
            frames = on.evaluate("() => window.__kaDeskPlateFrames || []")
            marked = [f for f in frames if f["mark"] is not None]
            if marked and frames[-1]["t"] - marked[0]["t"] >= AFTER_SECONDS * 1000:
                break
            if time.monotonic() >= deadline:
                break
            time.sleep(0.2)
        on.evaluate("() => { window.__kaDeskPlateStop = true; }")
        context.plate_frames = on.evaluate("() => window.__kaDeskPlateFrames || []")
    return context.plate_frames


def _marked(context: Context) -> list[dict]:
    frames = _plate_frames(context)
    marked = [f for f in frames if f["mark"] is not None]
    assert marked, "No mark was drawn in the header while it was watched."
    wrong = []
    for f in marked:
        mark = f["mark"]
        at = round(f["t"] - marked[0]["t"])
        if not mark["plate"]:
            wrong.append(f"at {at} ms its words stood on no plate")
        elif not mark["own"]:
            wrong.append(f"at {at} ms its chip held other words than the mark's")
        else:
            g, w = mark["ground"], mark["words"]
            if not (w["left"] >= g["left"] - 0.5 and w["right"] <= g["right"] + 0.5
                    and w["top"] >= g["top"] - 0.5 and w["bottom"] <= g["bottom"] + 0.5):
                wrong.append(f"at {at} ms its words {w} lay outside its chip {g}")
    assert not wrong, f"The header's new mark left its chip: {wrong[:5]}"
    return marked


@then(
    "in every frame the header's new mark was drawn, its words lay inside a chip of its own, "
    "and that chip rose with them to its resting place"
)
def mark_chip_rose(context: Context) -> None:
    marked = _marked(context)
    tops = [f["mark"]["ground"]["top"] for f in marked]
    rest = tops[-1]
    assert max(tops) - rest >= 4, f"The mark's chip did not rise: its top went {tops[:20]}."
    assert abs(min(tops) - rest) <= 0.5, f"The mark's chip did not end at its resting place: {tops[-10:]}."
    assert all(abs(t - rest) <= 0.5 for t in tops[-5:]), f"The mark's chip did not stand still: {tops[-10:]}."


@then(
    "in every frame the header's new mark was drawn, its words lay inside a chip of its own, "
    "which stood at its resting place"
)
def mark_chip_still(context: Context) -> None:
    marked = _marked(context)
    tops = [f["mark"]["ground"]["top"] for f in marked]
    assert max(tops) - min(tops) <= 0.5, f"The mark's chip moved: its top went {tops[:20]}."


@then("the chip of the header's state words was drawn in every frame and stood still")
def state_chip_still(context: Context) -> None:
    frames = [f for f in _plate_frames(context) if f["state"] is not None]
    assert frames, "The header's state words were drawn in no frame."
    off = [round(f["t"] - frames[0]["t"]) for f in frames if not f["state"]["plate"]]
    assert not off, f"The header's state words stood on no chip at {off[:5]} ms."
    tops = [f["state"]["ground"]["top"] for f in frames]
    lefts = [f["state"]["ground"]["left"] for f in frames]
    assert max(tops) - min(tops) <= 0.5 and max(lefts) - min(lefts) <= 0.5, (
        f"The state's chip moved: tops {sorted(set(tops))[:10]}, lefts {sorted(set(lefts))[:10]}."
    )
