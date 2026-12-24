"""The steps of the scenarios in which a change mark is watched frame by frame: it rises once while
motion runs, it appears at rest while motion is stopped, and its age moves on without moving it.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
and reads one line's words and its mark in every frame the browser draws, as
`features/change_marks.py` says. How far the mark rises and how long it takes are the DESIGN row
for *Live state change* (DESIGN.md § Components, Motion: 240ms, 8px), read with room for the
browser's frames as the kept change-line scenario reads it.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from change_marks import carries_mark, start_watching, stop_watching, watched_frames
from ka_desk import Desk, new_desk
from motion_page import STILL_PX
from playwright.sync_api import Page

WATCH_SECONDS = 4.0
AGE_WATCH_SECONDS = 110.0
POLL_SECONDS = 0.2
AFTER_AGE_SECONDS = 2.0
# A settle, not a wait: a mark's own rise when it first appeared ends within the DESIGN row's 240ms,
# read with room for the browser's frames (0.4 seconds). A watch of its age starts after it, so the
# rise is not read as a move the age made.
APPEARANCE_SETTLE_SECONDS = 0.4


def desk(context: Context) -> Desk:
    if not hasattr(context, "desk"):
        context.desk = new_desk()
        context.add_cleanup(context.desk.clean_up)
    return context.desk


def page(context: Context) -> Page:
    current = desk(context).page
    assert current is not None, "ka-desk is not open."
    return current


def frames_until_done(on: Page, seconds: float) -> list[dict]:
    deadline = time.monotonic() + seconds + 5
    while True:
        frames = watched_frames(on)
        if frames and frames[-1]["t"] - frames[0]["t"] >= seconds * 1000 - 50:
            return frames
        if time.monotonic() >= deadline:
            return frames
        time.sleep(POLL_SECONDS)


def marked_frames(context: Context) -> list[dict]:
    frames = getattr(context, "mark_frames", None)
    if frames is None:
        frames = frames_until_done(page(context), context.mark_watch_seconds)
        context.mark_frames = frames
    seen = [frame for frame in frames if frame["line"] is not None and frame["line"]["mark"] is not None]
    assert seen, (
        f"The line {context.watched_line!r} never carried a mark while it was watched; "
        f"it read {[f['line']['own'] for f in frames if f['line'] is not None][-1:]!r}."
    )
    return seen


# ---------------------------------------------------------------------------------------------
# When


@when('the mark on the line "{line}" in "{heading}" is watched for')
def watch_mark(context: Context, line: str, heading: str) -> None:
    context.watched_line = line
    context.mark_watch_seconds = WATCH_SECONDS
    context.mark_frames = None
    start_watching(page(context), heading, line, WATCH_SECONDS)


@when('the mark on the line "{line}" in "{heading}" is watched until its age reads "{age}"')
def watch_mark_until_age(context: Context, line: str, heading: str, age: str) -> None:
    on = page(context)
    context.watched_line = line
    context.mark_frames = None
    time.sleep(APPEARANCE_SETTLE_SECONDS)
    start_watching(on, heading, line, AGE_WATCH_SECONDS)
    deadline = time.monotonic() + AGE_WATCH_SECONDS
    while time.monotonic() < deadline:
        frames = watched_frames(on)
        if frames and frames[-1]["line"] and frames[-1]["line"]["mark"] and age in frames[-1]["line"]["own"]:
            break
        time.sleep(POLL_SECONDS)
    time.sleep(AFTER_AGE_SECONDS)
    stop_watching(on)
    context.mark_frames = watched_frames(on)


# ---------------------------------------------------------------------------------------------
# Then


@then("the mark showed with its word and its age in its first frame, fully opaque in every frame")
def mark_whole_at_once(context: Context) -> None:
    seen = marked_frames(context)
    first = seen[0]["line"]["own"]
    assert carries_mark(first), f"In its first frame the line did not show the mark's words: {first!r}"
    faded = [round(frame["line"]["mark"]["opacity"], 3) for frame in seen
             if frame["line"]["mark"]["opacity"] < 0.99]
    assert not faded, f"The mark was drawn partly transparent: {faded[:5]}"


@then("the mark rose to its resting place within {seconds:g} seconds of showing, and then stood still")
def mark_rose(context: Context, seconds: float) -> None:
    seen = marked_frames(context)
    first = seen[0]["t"]
    rest = seen[-1]["line"]["mark"]["top"]
    risen = [frame["line"]["mark"]["top"] - rest for frame in seen if frame["t"] - first <= seconds * 1000]
    assert any(offset >= 2 for offset in risen), (
        f"The mark did not rise: in its first {seconds} seconds it stood at most "
        f"{max(risen, default=0):.2f} CSS pixels below its resting place."
    )
    late = [(round(frame["t"] - first), round(frame["line"]["mark"]["top"] - rest, 2)) for frame in seen
            if frame["t"] - first > seconds * 1000 and abs(frame["line"]["mark"]["top"] - rest) >= STILL_PX]
    assert not late, f"The mark was still moving after {seconds} seconds: {late[:5]}"


@then("the mark stood at its resting place in every frame it was drawn")
def mark_still(context: Context) -> None:
    seen = marked_frames(context)
    rest = seen[-1]["line"]["mark"]["top"]
    moved = [(round(frame["t"] - seen[0]["t"]), round(frame["line"]["mark"]["top"] - rest, 2))
             for frame in seen if abs(frame["line"]["mark"]["top"] - rest) >= STILL_PX]
    assert not moved, f"The mark was drawn away from its resting place: {moved[:5]}"


@then("the line's own words stood still in every frame they were drawn")
def words_still(context: Context) -> None:
    seen = [frame for frame in marked_frames(context) if frame["line"]["words"] is not None]
    assert seen, f"The words {context.watched_line!r} were never found in the line."
    rest = seen[-1]["line"]["words"]["top"]
    moved = [(round(frame["t"] - seen[0]["t"]), round(frame["line"]["words"]["top"] - rest, 2))
             for frame in seen if abs(frame["line"]["words"]["top"] - rest) >= STILL_PX]
    assert not moved, f"The line's own words moved: {moved[:5]}"


@then('the mark\'s age went from "{before}" to "{after}" while it was watched, and the mark did not move')
def age_moved_on_still(context: Context, before: str, after: str) -> None:
    seen = marked_frames(context)
    texts = [frame["line"]["own"] for frame in seen]
    assert carries_mark(texts[0], before), f"The mark did not read {before!r} at first: {texts[0]!r}"
    assert carries_mark(texts[-1], after), f"The mark did not come to read {after!r}: {texts[-1]!r}"
    rest = seen[-1]["line"]["mark"]["top"]
    moved = [(round(frame["t"] - seen[0]["t"]), round(frame["line"]["mark"]["top"] - rest, 2))
             for frame in seen if abs(frame["line"]["mark"]["top"] - rest) >= STILL_PX]
    assert not moved, f"The mark moved while only its age changed: {moved[:5]}"
