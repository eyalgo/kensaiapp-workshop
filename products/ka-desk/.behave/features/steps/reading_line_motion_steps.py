"""The steps of the scenarios in which a line among the change's lines in *Where the project stands*
saying that the change reading stopped being given, or is given again, is watched in every frame: it rises once while motion
runs, it appears at once at rest while motion is stopped, and its age moves on without moving it
(the change's spec, CP-576 and CP-579).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
and finds the line as `features/reading_lines.py` says. How far the line rises and how long it
takes are the DESIGN row for *Live state change* (240ms), read with room for the browser's frames
as the kept mark scenarios read it (0.4 seconds).
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from change_marks import start_watching, stop_watching, watched_frames
from ka_desk import Desk, new_desk
from motion_page import STILL_PX
from playwright.sync_api import Page
from reading_lines import LINES_WATCH_JS, STANDS, is_noted_line, noted

LINE_WATCH_SECONDS = 30.0
AGE_WATCH_SECONDS = 110.0
AFTER_SECONDS = 1.5
AFTER_AGE_SECONDS = 2.0
# A settle, not a wait: the line's own rise when it first appeared ends within the DESIGN row's
# 240ms, read with room for the browser's frames (0.4 seconds). A watch of its age starts after it,
# so the rise is not read as a move the age made (CP-576, CP-579).
APPEARANCE_SETTLE_SECONDS = 0.4
OPAQUE = 0.99


def desk(context: Context) -> Desk:
    if not hasattr(context, "desk"):
        context.desk = new_desk()
        context.add_cleanup(context.desk.clean_up)
    return context.desk


def page(context: Context) -> Page:
    current = desk(context).page
    assert current is not None, "ka-desk is not open."
    return current


@when('the lines of "Where the project stands" are watched in every frame')
def watch_lines(context: Context) -> None:
    context.line_frames = None
    page(context).evaluate(LINES_WATCH_JS, {"heading": STANDS, "seconds": LINE_WATCH_SECONDS})


def _line_track(context: Context, label: str) -> list[tuple[float, dict]]:
    """For each frame from the first that drew the noted line, the time and the line as drawn."""
    on = page(context)
    words = noted(context, label)

    def track(frames: list[dict]) -> list[tuple[float, dict]]:
        return [(frame["t"], line) for frame in frames for line in frame["lines"]
                if is_noted_line(line["own"], words)]

    deadline = time.monotonic() + LINE_WATCH_SECONDS + 5
    while True:
        frames = on.evaluate("() => window.__kaDeskLineFrames || []")
        seen = track(frames)
        if seen and frames[-1]["t"] - seen[0][0] >= AFTER_SECONDS * 1000:
            break
        if time.monotonic() >= deadline:
            break
        time.sleep(0.2)
    on.evaluate("() => { window.__kaDeskLineStop = true; }")
    seen = track(on.evaluate("() => window.__kaDeskLineFrames || []"))
    assert seen, f"The line noted as {label!r} was drawn in no frame while \"Where the project stands\" was watched."
    return seen


@then('the line noted as "{label}" showed its words and its age in the first frame it was drawn, fully opaque in every frame')
def line_whole_at_once(context: Context, label: str) -> None:
    seen = _line_track(context, label)
    faint = [round(line["opacity"], 3) for _, line in seen if line["opacity"] < OPAQUE]
    assert not faint, f"The line noted as {label!r} was drawn less than fully opaque: {faint[:5]!r}"


@then('the line noted as "{label}" rose once to its resting place within {seconds:g} seconds of showing, and then stood still')
def line_rose_once(context: Context, label: str, seconds: float) -> None:
    seen = _line_track(context, label)
    first_t = seen[0][0]
    rest = seen[-1][1]["top"]
    assert rest is not None, f"The line noted as {label!r} has no words drawn."
    offsets = [(t, line["top"] - rest) for t, line in seen]
    assert offsets[0][1] >= STILL_PX, (
        f"The line noted as {label!r} did not rise: its first frame stood {offsets[0][1]:.2f} CSS pixels "
        "below its resting place."
    )
    late = [round(t - first_t) for t, offset in offsets if abs(offset) >= STILL_PX and t - first_t > seconds * 1000]
    assert not late, f"The line noted as {label!r} was still moving {late[-1]} ms after it showed."
    above = [round(offset, 2) for _, offset in offsets if offset <= -STILL_PX]
    assert not above, f"The line noted as {label!r} moved above its resting place: {above[:5]!r}"


@then('the line noted as "{label}" stood at its resting place in every frame it was drawn')
def line_stood_still(context: Context, label: str) -> None:
    seen = _line_track(context, label)
    tops = [line["top"] for _, line in seen]
    assert max(tops) - min(tops) < STILL_PX, (
        f"The line noted as {label!r} moved by {max(tops) - min(tops):.2f} CSS pixels while it was drawn."
    )


# ---------------------------------------------------------------------------------------------
# When — a noted line watched until its age moves on (read by the kept mark-watch steps)


@when('the line noted as "{label}" among the change\'s lines is watched until its age reads "{age}"')
def watch_noted_until_age(context: Context, label: str, age: str) -> None:
    on = page(context)
    words = noted(context, label)
    context.watched_line = words
    context.mark_frames = None
    time.sleep(APPEARANCE_SETTLE_SECONDS)
    start_watching(on, STANDS, words, AGE_WATCH_SECONDS)
    deadline = time.monotonic() + AGE_WATCH_SECONDS
    while time.monotonic() < deadline:
        frames = watched_frames(on)
        last = frames[-1]["line"] if frames else None
        if last and last["mark"] and age in last["own"]:
            break
        time.sleep(0.2)
    time.sleep(AFTER_AGE_SECONDS)
    stop_watching(on)
    context.mark_frames = watched_frames(on)
