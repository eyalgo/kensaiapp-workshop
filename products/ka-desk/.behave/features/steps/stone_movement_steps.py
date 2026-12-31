"""The steps of the scenarios in which the stone of a step that changes moves once in the scene,
while motion runs, in the view that marks the step's line in *Where the project stands*, and in which nothing
else in the scene takes part (the change's spec, CP-570 to CP-573).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`), and watches the scene in every frame the browser draws as
`features/stone_watch.py` says. A stone is found by the name of the step it stands for, as the
scene's contract gives it; where two steps share a name, the second stone of that name is the one
the scene holds after the first.

How long a stone's movement may take is the DESIGN row for *Live state change*, 240ms, read with
room for the browser's frames as the kept mark scenarios read it (0.4 seconds). No step names a
sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from journey_server_fixture import ScriptedServer
from ka_desk import Desk, new_desk
from motion_page import STILL_PX
from playwright.sync_api import Page, expect
from stone_watch import (
    box_offset,
    first_frame_without,
    first_marked_frame,
    keyed_objects,
    object_label,
    place_offset,
    recorded_frames,
    scene_looks,
    start_recording,
    stone_in,
    stones_named,
    stop_recording,
    wait_for_frames,
)

# The longest a recording runs, so that a forgotten one never outlives its scenario.
RECORD_SECONDS = 150.0
# How long to keep recording after the frame a step waits for, so that a movement played again
# or a stone that never comes to rest shows.
AFTER_SECONDS = 2.0
SCREEN_TIMEOUT_MS = 60_000
PROJECT_NAME = "Project name"
OPEN_THE_PROJECT = "Open the project"
# How long a step waits for the frame it needs, which covers a lost server answering again.
WAIT_SECONDS = 120.0
# A movement starts in the view that gives the mark: the frame that draws the mark, or the one
# before it where the two land in the same view a frame apart.
FRAME_SLACK_MS = 50.0
# A stone's resting place, against where another stood: the scene's own tolerance (CP-554).
PLACE_PX = 1.0


def desk(context: Context) -> Desk:
    if not hasattr(context, "desk"):
        context.desk = new_desk()
        context.add_cleanup(context.desk.clean_up)
    return context.desk


def page(context: Context) -> Page:
    current = desk(context).page
    assert current is not None, "ka-desk is not open."
    return current


def server(context: Context) -> ScriptedServer:
    scripted = getattr(context, "scripted_server", None)
    assert scripted is not None, "No instance's core holds a scripted journey server."
    return scripted


def _keep(context: Context, frames: list[dict]) -> list[dict]:
    assert frames, "The scene was not watched: no frame was recorded."
    context.stone_frames = frames
    context.scene_looks = scene_looks(frames)
    assert context.scene_looks, "No look at the scene's geometry was recorded."
    return frames


def frames_through_mark(context: Context, line: str) -> list[dict]:
    """The frames recorded until `AFTER_SECONDS` past the first frame in which a line of *Running
    now* holding `line` carried a mark."""
    cached = getattr(context, "stone_frames", None)
    if cached is not None:
        return cached
    on = page(context)

    def done(frames: list[dict]) -> bool:
        index = first_marked_frame(frames, line)
        return index is not None and frames[-1]["t"] - frames[index]["t"] >= AFTER_SECONDS * 1000

    return _keep(context, wait_for_frames(on, done, WAIT_SECONDS))


def frames_now(context: Context) -> list[dict]:
    """The frames recorded until `AFTER_SECONDS` from now."""
    cached = getattr(context, "stone_frames", None)
    if cached is not None:
        return cached
    on = page(context)
    time.sleep(AFTER_SECONDS)
    stop_recording(on)
    return _keep(context, recorded_frames(on))


def _marked_at(frames: list[dict], line: str) -> float:
    index = first_marked_frame(frames, line)
    assert index is not None, (
        f'No line of "Where the project stands" holding {line!r} carried a mark while the scene was watched; '
        f"the last frame drew {frames[-1]['lines']!r}."
    )
    return frames[index]["t"]


def _moved_once(context: Context, name: str, ordinal: int, line: str, seconds: float) -> dict:
    frames = frames_through_mark(context, line)
    mark_t = _marked_at(frames, line)
    present = [(frame["t"], stone) for frame in frames
               if (stone := stone_in(frame, name, ordinal)) is not None]
    label = f"The {'second ' if ordinal else ''}stone of {name!r}"
    assert present, f"{label} was drawn in no frame."
    rest = present[-1][1]["box"]
    moving = [t for t, stone in present if box_offset(stone["box"], rest) >= STILL_PX]
    assert moving, (
        f"{label} never moved: it stood at its place in every one of the {len(present)} frames it "
        f"was drawn, around the view that marked {line!r}."
    )
    assert min(moving) >= mark_t - FRAME_SLACK_MS, (
        f"{label} moved {mark_t - min(moving):.0f} ms before the view that marked {line!r}."
    )
    assert max(moving) <= mark_t + seconds * 1000, (
        f"{label} was still moving {max(moving) - mark_t:.0f} ms after the view that marked "
        f"{line!r}, past {seconds * 1000:.0f} ms."
    )
    return rest


def _stood_where(context: Context, rest: dict, before: str) -> None:
    frames = context.stone_frames
    earlier = stone_in(frames[0], before, 0)
    assert earlier is not None, f"The stone of {before!r} was not drawn when the scene began to be watched."
    offset = box_offset(earlier["box"], rest)
    assert offset <= PLACE_PX, (
        f"The stone came to rest {offset:.1f} CSS pixels from where the stone of {before!r} stood."
    )


# ---------------------------------------------------------------------------------------------
# When


@when("the scene's stones, gates and posts are watched in every frame")
def watch_stones(context: Context) -> None:
    context.stone_frames = None
    start_recording(page(context), RECORD_SECONDS)


@when('the scripted journey server now reads no change as running for "{project}"')
def server_now_reads_no_change(context: Context, project: str) -> None:
    context.changed_at = time.monotonic()
    server(context).set_change(project)


@when('the owner opens the project "{project}" again from the header\'s project with the keyboard alone')
def reopen_with_keyboard(context: Context, project: str) -> None:
    """The same project opened again, as the kept reopening steps open it, but with the keyboard
    alone, so that the scene's turn toward the pointer takes no part in what the stones show."""
    on = page(context)
    control = (
        on.get_by_role("banner").first
        .locator("button, a[href], [role=button], [role=link]")
        .filter(has_text=project)
        .first
    )
    expect(control).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    control.focus()
    on.keyboard.press("Enter")
    box = on.get_by_role("textbox", name=PROJECT_NAME).first
    expect(box).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    box.focus()
    box.fill("")
    box.press_sequentially(project)
    expect(on.get_by_role("button", name=OPEN_THE_PROJECT, exact=True).first).to_be_enabled(
        timeout=SCREEN_TIMEOUT_MS
    )
    context.entered_at = time.monotonic()
    box.press("Enter")


# ---------------------------------------------------------------------------------------------
# Then — a stone that moves


@then(
    'the stone of "{name}" moved once, starting in the view in which the line "{line}" in '
    '"Where the project stands" first carried a mark, and came to rest within {seconds:g} seconds of that view'
)
def stone_moved_once(context: Context, name: str, line: str, seconds: float) -> None:
    _moved_once(context, name, 0, line, seconds)


@then(
    'the second stone of "{name}" moved once, starting in the view in which the line "{line}" in '
    '"Where the project stands" first carried a mark, and came to rest within {seconds:g} seconds of that view'
)
def second_stone_moved_once(context: Context, name: str, line: str, seconds: float) -> None:
    _moved_once(context, name, 1, line, seconds)


@then(
    'the stone of "{name}" moved once, starting in the view in which the line "{line}" in '
    '"Where the project stands" first carried a mark, and came to rest within {seconds:g} seconds of that view, '
    'where the stone of "{before}" stood before it'
)
def stone_moved_once_to_place(context: Context, name: str, line: str, seconds: float, before: str) -> None:
    rest = _moved_once(context, name, 0, line, seconds)
    _stood_where(context, rest, before)


# ---------------------------------------------------------------------------------------------
# Then — what stands still


def _still_objects(frames: list[dict], leave_out: tuple | None) -> list[str]:
    """Each stone, gate and post, but `leave_out`, whose body moved between two frames it was
    drawn in."""
    first_seen: dict[tuple, tuple[dict, dict]] = {}
    moved: list[str] = []
    named: set[str] = set()
    for frame in frames:
        for key, item in keyed_objects(frame).items():
            if leave_out is not None and key[:2] == leave_out:
                continue
            if key not in first_seen:
                first_seen[key] = (item, frame["size"])
                continue
            then, then_size = first_seen[key]
            offset = place_offset(then["box"], then_size, item["box"], frame["size"])
            if offset >= STILL_PX:
                label = object_label(item, key[2])
                if label not in named:
                    named.add(label)
                    moved.append(
                        f"{label} by {offset:.1f} CSS pixels (scene {then_size['width']:.0f}x"
                        f"{then_size['height']:.0f} then {frame['size']['width']:.0f}x{frame['size']['height']:.0f})"
                    )
    return moved


@then('every stone, gate and post but the stone of "{name}" stood still in every frame')
def others_stood_still(context: Context, name: str) -> None:
    frames = context.stone_frames
    assert frames, "The scene was not watched."
    moved = _still_objects(frames, ("stone", name))
    assert not moved, f"These moved while the scene was watched: {moved}"


@then("no stone, gate or post moved while it was watched")
def nothing_moved(context: Context) -> None:
    frames = frames_now(context)
    moved = _still_objects(frames, None)
    assert not moved, f"These moved while the scene was watched: {moved}"


@then('the line "{line}" in "Where the project stands" carried a mark while the scene was watched, and no stone, gate or post moved')
def marked_and_nothing_moved(context: Context, line: str) -> None:
    frames = frames_through_mark(context, line)
    _marked_at(frames, line)
    moved = _still_objects(frames, None)
    assert not moved, f"These moved while the scene was watched: {moved}"


@then('the stone of "{name}" stood in every frame where the stone of "{before}" stood before it')
def stone_stood_at_place(context: Context, name: str, before: str) -> None:
    frames = frames_now(context)
    earlier = stone_in(frames[0], before, 0)
    assert earlier is not None, f"The stone of {before!r} was not drawn when the scene began to be watched."
    present = [stone for frame in frames if (stone := stone_in(frame, name, 0)) is not None]
    assert present, f"The stone of {name!r} was drawn in no frame."
    worst = max(box_offset(earlier["box"], stone["box"]) for stone in present)
    assert worst < STILL_PX, (
        f"The stone of {name!r} stood {worst:.1f} CSS pixels from where the stone of {before!r} stood, "
        f"in one of the {len(present)} frames it was drawn."
    )


# ---------------------------------------------------------------------------------------------
# Then — a stone that leaves


def _frames_past_leaving(context: Context, line: str) -> list[dict]:
    """The frames recorded until `AFTER_SECONDS` past the first frame in which "Where the project stands" no
    longer showed `line`."""
    return wait_for_frames(
        page(context),
        lambda found: (index := first_frame_without(found, line)) is not None
        and found[-1]["t"] - found[index]["t"] >= AFTER_SECONDS * 1000,
        WAIT_SECONDS,
    )


@then('the stone of "{name}" was drawn in no frame from the first in which "Where the project stands" no longer showed "{line}"')
def stone_gone_at_once(context: Context, name: str, line: str) -> None:
    frames = _keep(context, _frames_past_leaving(context, line))
    index = first_frame_without(frames, line)
    assert index is not None, f'"Where the project stands" showed {line!r} in every frame, or in none.'
    late = [round(frame["t"] - frames[index]["t"]) for frame in frames[index:] if stones_named(frame, name)]
    assert not late, (
        f"The stone of {name!r} was still drawn {late[-1]} ms after \"Where the project stands\" stopped showing {line!r}."
    )


@then('the scene drew no stone in any frame from the first in which "Where the project stands" no longer showed "{line}"')
def no_stone_at_once(context: Context, line: str) -> None:
    frames = _keep(context, _frames_past_leaving(context, line))
    index = first_frame_without(frames, line)
    assert index is not None, f'"Where the project stands" showed {line!r} in every frame, or in none.'
    late = [
        round(frame["t"] - frames[index]["t"])
        for frame in frames[index:]
        if any(item["kind"] == "stone" for item in frame["objects"])
    ]
    assert not late, f"A stone was still drawn {late[-1]} ms after \"Where the project stands\" stopped showing {line!r}."


# ---------------------------------------------------------------------------------------------
# Then — the ball and the paint of a moving stone


@then('the ball on the stone of "{name}" stood on it in every frame')
def ball_stayed_on(context: Context, name: str) -> None:
    frames = context.stone_frames
    assert frames, "The scene was not watched."
    checked = 0
    for frame in frames:
        stone = stone_in(frame, name, 0)
        balls = [mark for mark in frame["marks"] if mark["mark"] == "ball" and mark["name"] == name]
        if stone is None:
            continue
        assert balls, f"In a frame that drew the stone of {name!r}, no ball stood on it."
        box = stone["box"]
        for ball in balls:
            middle = (ball["box"]["left"] + ball["box"]["right"]) / 2
            assert box["left"] <= middle <= box["right"], (
                f"The ball for {name!r} stood at {middle:.1f}, off its stone at "
                f"{box['left']:.1f} to {box['right']:.1f}."
            )
        checked += 1
    assert checked, f"The stone of {name!r} was drawn in no frame."


@then('no colour and no opacity of the stone of "{name}" changed in any frame')
def stone_paint_kept(context: Context, name: str) -> None:
    frames = context.stone_frames
    assert frames, "The scene was not watched."
    present = [stone for frame in frames if (stone := stone_in(frame, name, 0)) is not None]
    assert present, f"The stone of {name!r} was drawn in no frame."
    paints = {stone["paint"] for stone in present}
    opacities = {round(stone["opacity"], 3) for stone in present}
    assert len(paints) == 1, f"The colours of the stone of {name!r} changed: {len(paints)} different sets."
    assert len(opacities) == 1, f"The opacity of the stone of {name!r} changed: {sorted(opacities)}."
