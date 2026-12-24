"""The steps of the scenarios in which the header says, with a mark beside its state words, that the
reading of which walks are running is no longer given or is given again, and in which the journey
reading's lines stay through the same project opened again (the change's spec, CP-592 to CP-600 and
CP-611).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). The header's mark is read as `features/header_marks.py`
says, and a line of a part as `features/change_marks.py` says.

The words of the header's two new marks are the change's text, written by the content seat, so no
step names them. A step notes a mark's words without its age, in the same notes as a line of
*Running now* (`features/reading_lines.py`), so that the steps that compare noted words, or look for
words a note must not hold, read a header mark as they read a line. The words a step does name are
the ones the spec pins: the header's state words, the window's title, the age words of CONTENT.md
and the journey reading's lines in the words CP-511 left them.
"""

from __future__ import annotations

import re
import time

from behave import given, then, when
from behave.runner import Context
from change_marks import AGE, JUST_NOW, carries_mark, line_texts, lines_holding
from header_marks import (
    header_marks,
    start_watching_header,
    stop_watching_header,
    watched_header_frames,
)
from journey_server_fixture import READ_WALK_STATES, ScriptedServer
from ka_desk import Desk, new_desk
from motion_page import PART_HEADINGS, STILL_PX, wait_until
from playwright.sync_api import Page
from reading_lines import RUNNING_NOW, note, noted, words_of

NEW_THING_TIMEOUT_MS = 10_000
# A lost server answering again, and the first listing after it, can take this long.
BACK_TIMEOUT_MS = 90_000
POLL_SECONDS = 0.1
HEADER_WATCH_SECONDS = 40.0
AFTER_SECONDS = 1.5
AGE_WATCH_SECONDS = 110.0
AFTER_AGE_SECONDS = 2.0
# A settle, not a wait: a mark's own rise when it first appeared ends within the DESIGN row's 240ms,
# read with room for the browser's frames. A watch of its age starts after it.
APPEARANCE_SETTLE_SECONDS = 0.4
OPAQUE = 0.99
A_MINUTE_OR_MORE = re.compile(r"(?:\d+ min ago|\d+ hr ago|1 day ago|\d+ days ago)$")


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


def state_words(on: Page) -> str:
    return on.evaluate(
        "() => { const h = document.querySelector('header, [role=banner]');"
        " return h ? h.innerText : ''; }"
    )


def age_of(mark: str) -> str:
    found = re.search(rf"·\s*({AGE})$", mark)
    return found.group(1) if found else ""


# ---------------------------------------------------------------------------------------------
# Given and When — what the scripted server lists and answers


@given("the scripted journey server does not list read_walk_states")
def server_does_not_list_walk_states(context: Context) -> None:
    scripted = server(context)
    scripted.tools = [tool for tool in scripted.tools if tool != READ_WALK_STATES]
    scripted.save()


@when('the scripted journey server now reads the walk as running for "{project}"')
def server_now_reads_walk_running(context: Context, project: str) -> None:
    context.changed_at = time.monotonic()
    server(context).set_walks_running(project, {"walk": [{"step": "specs", "run": "specs"}]})


# ---------------------------------------------------------------------------------------------
# Then — the header's mark, found and noted


def _one_mark_beside(on: Page, state: str, age: str, unlike: str | None, like: str | None) -> str | None:
    if state not in state_words(on):
        return None
    marks = header_marks(on)
    if len(marks) != 1 or age_of(marks[0]) != age:
        return None
    words = words_of(marks[0])
    if unlike is not None and words.casefold() == unlike.casefold():
        return None
    if like is not None and words != like:
        return None
    return marks[0]


def _wait_for_header_mark(
    context: Context, state: str, age: str, unlike: str | None = None, like: str | None = None,
    timeout_ms: int = BACK_TIMEOUT_MS,
) -> str:
    on = page(context)
    wait_until(
        lambda: _one_mark_beside(on, state, age, unlike, like) is not None,
        timeout_ms,
        lambda: (
            f'The header does not carry one mark ending "· {age}" beside {state!r}'
            + (f", in words other than {unlike!r}" if unlike is not None else "")
            + (f", in the words {like!r}" if like is not None else "")
            + f": its marks are {header_marks(on)!r}, and it reads {state_words(on)!r}"
        ),
    )
    found = _one_mark_beside(on, state, age, unlike, like)
    assert found is not None
    return found


@then('the header carries a mark beside its state words "{state}", ending "· just now", noted as "{label}"')
def header_mark_noted(context: Context, state: str, label: str) -> None:
    note(context, label, _wait_for_header_mark(context, state, JUST_NOW))


@then(
    'the header carries a mark beside its state words "{state}", ending "· just now", in words other '
    'than the mark noted as "{other}", noted as "{label}"'
)
def header_other_mark_noted(context: Context, state: str, other: str, label: str) -> None:
    note(context, label, _wait_for_header_mark(context, state, JUST_NOW, unlike=noted(context, other)))


@then(
    'the header carries a mark beside its state words "{state}", ending "· just now", in the same '
    'words as the mark noted as "{other}"'
)
def header_same_mark(context: Context, state: str, other: str) -> None:
    _wait_for_header_mark(context, state, JUST_NOW, like=noted(context, other))


@then(
    'within 10 seconds, the header carries the mark noted as "{label}", ending "· {age}", beside its '
    'state words "{state}"'
)
def header_kept_mark(context: Context, label: str, age: str, state: str) -> None:
    _wait_for_header_mark(context, state, age, like=noted(context, label), timeout_ms=NEW_THING_TIMEOUT_MS)


@then('the header carries the mark noted as "{label}", at an age of a minute or more')
def header_kept_mark_old_enough(context: Context, label: str) -> None:
    on = page(context)
    words = noted(context, label)

    def kept() -> bool:
        marks = header_marks(on)
        return (len(marks) == 1 and words_of(marks[0]) == words
                and A_MINUTE_OR_MORE.search(marks[0]) is not None)

    wait_until(
        kept,
        NEW_THING_TIMEOUT_MS,
        lambda: f"The header does not carry {label!r} at an age of a minute or more: {header_marks(on)!r}",
    )


@then("for {seconds:g} seconds, the header carries no mark")
def header_unmarked_for(context: Context, seconds: float) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        marks = header_marks(on)
        assert not marks, f"The header carries a mark: {marks!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then(
    'for {seconds:g} seconds, no line of the project view carries a mark, but the line noted as '
    '"{line}" in "Running now", and the header carries only the mark noted as "{mark}"'
)
def only_these_marked(context: Context, seconds: float, line: str, mark: str) -> None:
    on = page(context)
    line_words, mark_words = noted(context, line), noted(context, mark)
    deadline = time.monotonic() + seconds
    while True:
        marks = header_marks(on)
        assert len(marks) == 1 and words_of(marks[0]) == mark_words, (
            f"The header does not carry {mark!r} alone: {marks!r}"
        )
        marked = [
            f"{heading}: {text}"
            for heading in PART_HEADINGS
            for text in line_texts(on, heading)
            if carries_mark(text)
            and not (heading == RUNNING_NOW and words_of(text) == line_words)
        ]
        assert not marked, f"These carry a mark: {marked!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


# ---------------------------------------------------------------------------------------------
# When and Then — the header watched in every frame


@when('the header is watched in every frame, with its state words "{state}"')
def watch_header(context: Context, state: str) -> None:
    on = page(context)
    marks = header_marks(on)
    context.header_mark_before = words_of(marks[0]) if marks else None
    context.header_frames = None
    start_watching_header(on, state, HEADER_WATCH_SECONDS)


def _new_mark_frames(context: Context) -> list[dict]:
    """Each frame, from the first that drew a mark other than the one standing when the watch began."""
    on = page(context)
    before = context.header_mark_before

    def track(frames: list[dict]) -> list[dict]:
        new = [index for index, frame in enumerate(frames)
               if frame["mark"] is not None and words_of(frame["mark"]["text"]) != before]
        return frames[new[0]:] if new else []

    if context.header_frames is None:
        deadline = time.monotonic() + HEADER_WATCH_SECONDS + 5
        while True:
            frames = watched_header_frames(on)
            seen = track(frames)
            if seen and frames[-1]["t"] - seen[0]["t"] >= AFTER_SECONDS * 1000:
                break
            if time.monotonic() >= deadline:
                break
            time.sleep(0.2)
        stop_watching_header(on)
        context.header_frames = watched_header_frames(on)
    seen = track(context.header_frames)
    assert seen, "No new mark was drawn in the header while it was watched."
    return seen


@then("the header's new mark showed its words and its age in the first frame it was drawn, fully opaque in every frame")
def header_mark_whole_at_once(context: Context) -> None:
    seen = _new_mark_frames(context)
    gaps = [round(frame["t"] - seen[0]["t"]) for frame in seen if frame["mark"] is None]
    assert not gaps, f"The new mark left the header after it showed, at {gaps[:5]} ms."
    faint = [round(frame["mark"]["opacity"], 3) for frame in seen if frame["mark"]["opacity"] < OPAQUE]
    assert not faint, f"The header's new mark was drawn less than fully opaque: {faint[:5]!r}"
    first = seen[0]["mark"]["text"]
    assert age_of(first), f"In its first frame the header's mark did not show its age: {first!r}"


@then("the header's new mark rose once to its resting place within {seconds:g} seconds of showing, and then stood still")
def header_mark_rose_once(context: Context, seconds: float) -> None:
    seen = _new_mark_frames(context)
    first_t = seen[0]["t"]
    rest = seen[-1]["mark"]["top"]
    offsets = [(frame["t"], frame["mark"]["top"] - rest) for frame in seen]
    assert offsets[0][1] >= STILL_PX, (
        f"The header's new mark did not rise: its first frame stood {offsets[0][1]:.2f} CSS pixels "
        "below its resting place."
    )
    late = [round(t - first_t) for t, offset in offsets if abs(offset) >= STILL_PX and t - first_t > seconds * 1000]
    assert not late, f"The header's new mark was still moving {late[-1]} ms after it showed."
    above = [round(offset, 2) for _, offset in offsets if offset <= -STILL_PX]
    assert not above, f"The header's new mark moved above its resting place: {above[:5]!r}"


@then("the header's new mark stood at its resting place in every frame it was drawn")
def header_mark_stood_still(context: Context) -> None:
    seen = _new_mark_frames(context)
    tops = [frame["mark"]["top"] for frame in seen]
    assert max(tops) - min(tops) < STILL_PX, (
        f"The header's new mark moved by {max(tops) - min(tops):.2f} CSS pixels while it was drawn."
    )


@then("the header's state words stood still in every frame they were drawn")
def header_state_still(context: Context) -> None:
    seen = [frame for frame in _new_mark_frames(context) if frame["state"] is not None]
    assert seen, "The header's state words were drawn in no frame after the new mark showed."
    tops = [frame["state"]["top"] for frame in seen]
    assert max(tops) - min(tops) < STILL_PX, (
        f"The header's state words moved by {max(tops) - min(tops):.2f} CSS pixels while the mark showed."
    )


@when('the header\'s mark is watched until its age reads "{age}"')
def watch_header_until_age(context: Context, age: str) -> None:
    on = page(context)
    time.sleep(APPEARANCE_SETTLE_SECONDS)
    context.header_mark_before = None
    start_watching_header(on, "", AGE_WATCH_SECONDS)
    deadline = time.monotonic() + AGE_WATCH_SECONDS
    while time.monotonic() < deadline:
        frames = watched_header_frames(on)
        last = frames[-1]["mark"] if frames else None
        if last and age_of(last["text"]) == age:
            break
        time.sleep(0.2)
    time.sleep(AFTER_AGE_SECONDS)
    stop_watching_header(on)
    context.header_frames = watched_header_frames(on)


@then('the header\'s mark\'s age went from "{before}" to "{after}" while it was watched, and the mark did not move')
def header_age_moved_on_still(context: Context, before: str, after: str) -> None:
    seen = [frame for frame in context.header_frames if frame["mark"] is not None]
    assert seen, "The header carried no mark while it was watched."
    gaps = [frame for frame in context.header_frames if frame["mark"] is None]
    assert not gaps, f"The header's mark was not drawn in {len(gaps)} frames while it was watched."
    words = {words_of(frame["mark"]["text"]) for frame in seen}
    assert len(words) == 1, f"The header's mark changed its words while only its age should move: {words!r}"
    assert age_of(seen[0]["mark"]["text"]) == before, f"The mark did not read {before!r} at first: {seen[0]['mark']['text']!r}"
    assert age_of(seen[-1]["mark"]["text"]) == after, f"The mark did not come to read {after!r}: {seen[-1]['mark']['text']!r}"
    rest = seen[-1]["mark"]["top"]
    moved = [(round(frame["t"] - seen[0]["t"]), round(frame["mark"]["top"] - rest, 2))
             for frame in seen if abs(frame["mark"]["top"] - rest) >= STILL_PX]
    assert not moved, f"The header's mark moved while only its age changed: {moved[:5]}"


# ---------------------------------------------------------------------------------------------
# Then — the journey reading's lines, kept or gone


@then('within 10 seconds, the line "{text}" in "{heading}" shows, carrying a mark ending "· {age}"')
def line_shows_with_age_soon(context: Context, text: str, heading: str, age: str) -> None:
    on = page(context)
    wait_until(
        lambda: any(age_of(line) == age for line in lines_holding(on, heading, text)),
        NEW_THING_TIMEOUT_MS,
        lambda: f'No line of {heading!r} that shows {text!r} carries a mark ending "· {age}": {line_texts(on, heading)!r}',
    )


@then('the line "{text}" in "{heading}" carries a mark whose age is a minute or more')
def line_carries_older_mark(context: Context, text: str, heading: str) -> None:
    on = page(context)
    wait_until(
        lambda: any(A_MINUTE_OR_MORE.search(line) for line in lines_holding(on, heading, text)),
        NEW_THING_TIMEOUT_MS,
        lambda: f"No line of {heading!r} that shows {text!r} carries a mark a minute old or more: {line_texts(on, heading)!r}",
    )


@then('for {seconds:g} seconds, neither "{first}" nor "{second}" shows "{text}"')
def neither_part_shows_for(context: Context, seconds: float, first: str, second: str, text: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        for heading in (first, second):
            shown = [line for line in line_texts(on, heading) if text.lower() in line.lower()]
            assert not shown, f"{heading!r} shows {text!r}: {shown!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)
