"""The steps that read the scene in the scenarios in which ka-desk keeps the steps of the change in
flight it has seen running while a project is open, and draws the ones the walk has gone past as one
blue stone with no ball, at the place its stone stood (the change's spec, CP-678 to CP-682 and
CP-688).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step reads, and the contract it relies on, are
`features/kept_step_page.py`'s, and a stone watched in every frame is read as
`features/stone_watch.py` reads it. The steps that read *Where the project stands* are
`features/steps/kept_step_steps.py`'s.
"""

from __future__ import annotations

import time

from approved_scene import wait_until
from behave import then
from behave.runner import Context
from kept_step_page import around_contrasts, balls_for, is_blue, light_and_ringed, stone_fill, stones_for
from motion_context import page
from motion_page import STILL_PX
from stone_watch import (
    box_offset,
    first_marked_frame,
    recorded_frames,
    scene_looks,
    stone_in,
    stop_recording,
    wait_for_frames,
)

NEW_THING_TIMEOUT_MS = 10_000
# How long to keep recording after the frame a step waits for (as `stone_movement_steps.py`).
AFTER_SECONDS = 2.0
WAIT_SECONDS = 120.0
FRAME_SLACK_MS = 50.0
ORDINALS = {"first": 1, "second": 2, "third": 3, "fourth": 4, "fifth": 5}


# ---------------------------------------------------------------------------------------------
# Then — the stones


@then('the scene draws one stone for "{name}", blue with no ball on it')
def one_blue_stone(context: Context, name: str) -> None:
    on = page(context)

    def look() -> str | None:
        stones = stones_for(on, name)
        if len(stones) != 1:
            return f"The scene draws {len(stones)} stones for {name!r}, not one."
        balls = balls_for(on, name)
        if balls:
            return f"The scene draws {len(balls)} balls on the stone of {name!r}."
        fill = stone_fill(on, stones[0])
        if not is_blue(fill):
            return f"The stone of {name!r} is filled {fill}, not the design's blue for completed steps."
        return None

    wait_until(lambda: look() is None, NEW_THING_TIMEOUT_MS, lambda: look() or "")


@then('the stone of "{name}" is light with an ink ring, and a ball stands on it')
def running_stone(context: Context, name: str) -> None:
    on = page(context)

    def look() -> str | None:
        stones = stones_for(on, name)
        if not stones:
            return f"The scene draws no stone for {name!r}."
        balls = balls_for(on, name)
        if not balls:
            return f"No ball stands on the stone of {name!r}."
        for stone in stones:
            ok, fill = light_and_ringed(on, stone)
            if not ok:
                return f"The stone of {name!r} is filled {fill}, not light with an unbroken ink ring."
        return None

    wait_until(lambda: look() is None, NEW_THING_TIMEOUT_MS, lambda: look() or "")


@then('the blue stone of "{name}" holds at least 3 to 1 against the scene around it')
def blue_stone_contrast(context: Context, name: str) -> None:
    on = page(context)
    one_blue_stone(context, name)
    found = around_contrasts(on, stones_for(on, name)[0])
    assert found, f"Nothing of the scene around the stone of {name!r} lies inside the window."
    under = [(colour, round(held, 2)) for colour, held in found if held < 3]
    assert not under, f"The stone of {name!r} holds under 3 to 1 against what lies around it: {under}"


# ---------------------------------------------------------------------------------------------
# Then — where the stones stand, watched in every frame


def _keep(context: Context, frames: list[dict]) -> list[dict]:
    assert frames, "The scene was not watched: no frame was recorded."
    context.stone_frames = frames
    context.scene_looks = scene_looks(frames)
    return frames


def _frames_now(context: Context) -> list[dict]:
    cached = getattr(context, "stone_frames", None)
    if cached is not None:
        return cached
    on = page(context)
    time.sleep(AFTER_SECONDS)
    stop_recording(on)
    return _keep(context, recorded_frames(on))


def _frames_through_mark(context: Context, line: str) -> list[dict]:
    cached = getattr(context, "stone_frames", None)
    if cached is not None:
        return cached

    def done(frames: list[dict]) -> bool:
        index = first_marked_frame(frames, line)
        return index is not None and frames[-1]["t"] - frames[index]["t"] >= AFTER_SECONDS * 1000

    return _keep(context, wait_for_frames(page(context), done, WAIT_SECONDS))


def _place_of(frame: dict, name: str) -> int | None:
    """A stone's place among the stones a frame drew, counting from 1 at the nearest: the stone
    whose drawn box has the lowest bottom edge."""
    stones = sorted((item for item in frame["objects"] if item["kind"] == "stone"),
                    key=lambda item: -item["box"]["bottom"])
    for index, item in enumerate(stones):
        if item["name"] == name:
            return index + 1
    return None


def _places(frame: dict) -> list[str]:
    return [item["name"] for item in sorted((item for item in frame["objects"] if item["kind"] == "stone"),
                                            key=lambda item: -item["box"]["bottom"])]


def _next_farther(frame: dict, name: str, other: str) -> None:
    mine, theirs = _place_of(frame, name), _place_of(frame, other)
    assert mine is not None and theirs is not None and mine == theirs + 1, (
        f"The stone of {name!r} does not stand at the next place farther than the stone of {other!r}: "
        f"from near to far the stones stand {_places(frame)!r}."
    )


def _moved_once(context: Context, name: str, line: str, seconds: float) -> None:
    frames = _frames_through_mark(context, line)
    index = first_marked_frame(frames, line)
    assert index is not None, f'No line of "Where the project stands" holding {line!r} carried a mark while the scene was watched.'
    mark_t = frames[index]["t"]
    present = [(frame["t"], stone) for frame in frames if (stone := stone_in(frame, name, 0)) is not None]
    assert present, f"The stone of {name!r} was drawn in no frame."
    rest = present[-1][1]["box"]
    moving = [t for t, stone in present if box_offset(stone["box"], rest) >= STILL_PX]
    assert moving, f"The stone of {name!r} never moved around the view that marked {line!r}."
    assert min(moving) >= mark_t - FRAME_SLACK_MS, (
        f"The stone of {name!r} moved {mark_t - min(moving):.0f} ms before the view that marked {line!r}."
    )
    assert max(moving) <= mark_t + seconds * 1000, (
        f"The stone of {name!r} was still moving {max(moving) - mark_t:.0f} ms after the view that marked {line!r}."
    )


@then(
    'the stone of "{name}" moved once, starting in the view in which the line "{line}" in '
    '"Where the project stands" first carried a mark, and came to rest within {seconds:g} seconds of that view, '
    'at the next place farther than the stone of "{other}"'
)
def moved_once_to_next_place(context: Context, name: str, line: str, seconds: float, other: str) -> None:
    _moved_once(context, name, line, seconds)
    _next_farther(context.stone_frames[-1], name, other)


@then(
    'the stone of "{name}" moved once, starting in the view in which the line "{line}" in '
    '"Where the project stands" first carried a mark, and came to rest within {seconds:g} seconds of that view, '
    'at the {ordinal} place, farther than the stone of "{other}"'
)
def moved_once_to_place(context: Context, name: str, line: str, seconds: float, ordinal: str,
                        other: str) -> None:
    assert ordinal in ORDINALS, ordinal
    _moved_once(context, name, line, seconds)
    last = context.stone_frames[-1]
    mine, theirs = _place_of(last, name), _place_of(last, other)
    assert mine == ORDINALS[ordinal] and theirs is not None and theirs < mine, (
        f"The stone of {name!r} came to rest at place {mine}, not the {ordinal} place farther than the "
        f"stone of {other!r}: from near to far the stones stand {_places(last)!r}."
    )


@then(
    'the stone of "{name}" stood at one place in every frame it was drawn, the next place farther '
    'than the stone of "{other}"'
)
def stood_at_one_next_place(context: Context, name: str, other: str) -> None:
    frames = _frames_now(context)
    present = [stone for frame in frames if (stone := stone_in(frame, name, 0)) is not None]
    assert present, f"The stone of {name!r} was drawn in no frame."
    worst = max(box_offset(present[0]["box"], stone["box"]) for stone in present)
    assert worst < STILL_PX, f"The stone of {name!r} moved by {worst:.1f} CSS pixels while it was watched."
    _next_farther(frames[-1], name, other)


@then('the stone of "{name}" stood in every frame where it stood before, and is now one blue stone with no ball on it')
def stood_and_turned_blue(context: Context, name: str) -> None:
    frames = _frames_now(context)
    earlier = stone_in(frames[0], name, 0)
    assert earlier is not None, f"The stone of {name!r} was not drawn when the scene began to be watched."
    for frame in frames:
        stones = [item for item in frame["objects"] if item["kind"] == "stone" and item["name"] == name]
        assert stones, f"The stone of {name!r} was not drawn in every frame."
        offset = box_offset(earlier["box"], stones[0]["box"])
        assert offset < STILL_PX, f"The stone of {name!r} moved by {offset:.1f} CSS pixels while it was watched."
    one_blue_stone(context, name)
