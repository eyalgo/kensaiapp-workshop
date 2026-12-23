"""The steps of the scenarios in which the project view's parts enter when it opens, the first key
press finishes the entrance, a newer view runs none, and a change line rises once.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
and reads the parts frame by frame as `features/motion_frames.py` says. The words a step looks for
are the parts' headings and the change line "No longer given by KensaiApp's journey server", which
the change's spec names among the lines the view gives today.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from motion_context import (
    SCREEN_TIMEOUT_MS,
    ENTRANCE_RECORD_SECONDS,
    WATCH_RECORD_SECONDS,
    page,
    window_size,
    recorded,
    not_at_rest,
)
from motion_frames import at_rest, start_recording, wait_for_recording
from motion_page import PART_HEADINGS, STILL_PX
from playwright.sync_api import expect


@when("the parts have had {seconds:g} seconds to come to rest")
def parts_settle(context: Context, seconds: float) -> None:
    time.sleep(seconds)


@when("the parts are watched from before the project opens")
def watch_parts_from_before(context: Context) -> None:
    context.recording_seconds = ENTRANCE_RECORD_SECONDS
    start_recording(page(context), ENTRANCE_RECORD_SECONDS)


@when("the parts are watched again")
def watch_parts_again(context: Context) -> None:
    context.recording_seconds = WATCH_RECORD_SECONDS
    start_recording(page(context), WATCH_RECORD_SECONDS)


@when('the line "{line}" in "{heading}" is watched for')
def watch_for_line(context: Context, line: str, heading: str) -> None:
    context.recording_seconds = WATCH_RECORD_SECONDS
    context.watched_line = line
    start_recording(page(context), WATCH_RECORD_SECONDS, line=line, within=heading)


@when("the owner moves the pointer across the parts while they enter")
def pointer_during_entrance(context: Context) -> None:
    on = page(context)
    expect(on.get_by_role("heading", name=PART_HEADINGS[0], exact=True).first).to_be_visible(
        timeout=SCREEN_TIMEOUT_MS
    )
    size = window_size(on)
    for fx in (0.3, 0.5, 0.7):
        on.mouse.move(size["width"] * fx, size["height"] * 0.5, steps=2)


@when("the owner presses Tab as soon as the project view's parts are shown")
def tab_during_entrance(context: Context) -> None:
    on = page(context)
    expect(on.get_by_role("heading", name=PART_HEADINGS[0], exact=True).first).to_be_visible(
        timeout=SCREEN_TIMEOUT_MS
    )
    on.wait_for_function(
        """headings => (window.__kaDeskFrames || []).some(
            frame => headings.every(name => name in frame.parts)
        )""",
        arg=list(PART_HEADINGS),
        polling="raf",
        timeout=SCREEN_TIMEOUT_MS,
    )
    # What Tab does with motion stopped: focus moves from the focused control to the next control
    # in document order that Tab can reach. Both are noted at the press, so the step after it can
    # tell where Tab sends focus without leaning on how ka-desk is built.
    on.evaluate(TAB_ORDER_NOTE)
    on.keyboard.press("Tab")


TAB_ORDER_NOTE = """() => {
    const reachable = [...document.querySelectorAll(
        'a[href], button, input, select, textarea, [tabindex]'
    )].filter((element) =>
        !element.disabled
        && element.tabIndex >= 0
        && element.getClientRects().length > 0
        && getComputedStyle(element).visibility !== 'hidden'
        && !element.closest('[inert]')
    );
    const from = document.activeElement;
    const at = reachable.indexOf(from);
    window.__kaDeskTabFrom = from;
    // A reading line can receive opening focus without becoming a recurring Tab stop.
    window.__kaDeskTabNext = at >= 0 ? reachable[at + 1] ?? null
      : reachable.find(element => from &&
          (from.compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING)) ?? null;
}"""


@then(
    "Tab moved focus from the control it was on to the next control in the page's Tab order, "
    "a control of the project view"
)
def tab_moved_focus_on(context: Context) -> None:
    on = page(context)
    found = on.evaluate(
        """(banner) => {
            const describe = (element) => element
                ? (element.getAttribute('aria-label') || element.innerText || element.tagName).trim()
                : null;
            const from = window.__kaDeskTabFrom;
            const next = window.__kaDeskTabNext;
            const onPage = !from || from === document.body || from === document.documentElement;
            return {
                from: onPage ? null : describe(from),
                next: describe(next),
                nextInBanner: !!next && !!banner && banner.contains(next),
                focused: describe(document.activeElement),
                movedToNext: !!next && document.activeElement === next,
            };
        }""",
        on.get_by_role("banner").first.element_handle(),
    )
    assert found["from"] is not None, "When Tab was pressed, focus was on the page itself, not on a control."
    assert found["next"] is not None, (
        f"Nothing follows {found['from']!r} in the page's Tab order, so the scenario's project view "
        "gave Tab nowhere to go."
    )
    assert not found["nextInBanner"], (
        f"The control after {found['from']!r} in Tab order is {found['next']!r}, in the header, not in "
        "the project view."
    )
    assert found["movedToNext"], (
        f"Tab moved focus from {found['from']!r} to {found['focused']!r}, not to the next control in "
        f"Tab order, {found['next']!r}."
    )


@then(
    "each part entered partly transparent or away from its resting place, and every part stood "
    "at rest and fully opaque within {seconds:g} seconds of the project view's first frame"
)
def parts_entered(context: Context, seconds: float) -> None:
    found = recorded(context)
    frames, rest = found["frames"], found["rest"]
    start = frames[0]["t"]
    early = [frame for frame in frames if frame["t"] - start <= 1_000]
    entered = {name for frame in early for name in not_at_rest(frame, rest)}
    missing = [name for name in PART_HEADINGS if name not in entered]
    assert not missing, (
        f"These parts did not enter: they stood at rest, fully opaque, from the project view's "
        f"first frame: {missing}."
    )
    late = [
        (round(frame["t"] - start), not_at_rest(frame, rest))
        for frame in frames
        if frame["t"] - start > seconds * 1000 and not_at_rest(frame, rest)
    ]
    assert not late, f"Parts were still entering after {seconds} seconds: {late[:5]}"
    context.entrance = found


@then("each part came to rest no earlier than the part before it in reading order")
def entrance_in_order(context: Context) -> None:
    found = context.entrance
    frames, rest = found["frames"], found["rest"]
    settled = {}
    for name in PART_HEADINGS:
        last_moving = [frame["t"] for frame in frames if not at_rest(frame["parts"][name], rest[name])]
        settled[name] = max(last_moving) if last_moving else frames[0]["t"]
    times = [settled[name] for name in PART_HEADINGS]
    out_of_order = [
        (PART_HEADINGS[index], PART_HEADINGS[index + 1])
        for index in range(len(times) - 1)
        if times[index + 1] < times[index] - 20
    ]
    assert not out_of_order, (
        f"Parts came to rest out of reading order: {out_of_order}; they came to rest at "
        f"{[round(t - frames[0]['t']) for t in times]} ms."
    )


@then("a part was still entering after the pointer last moved")
def entrance_outlasted_pointer(context: Context) -> None:
    found = context.entrance
    moves = found["moves"]
    assert moves, "The pointer was not seen to move."
    last = max(moves)
    after = [frame for frame in found["frames"] if frame["t"] > last + 20]
    still = [frame for frame in after if not_at_rest(frame, found["rest"])]
    assert still, "No part was entering once the pointer had moved: the pointer's move finished the entrance."


@then("a part was still entering when Tab was pressed")
def entering_at_tab(context: Context) -> None:
    found = recorded(context)
    context.entrance = found
    keys = found["keys"]
    assert keys, "No key press was seen."
    pressed = keys[-1]
    before = [frame for frame in found["frames"] if frame["t"] <= pressed]
    assert before, (
        "No complete project frame was recorded before Tab was pressed: "
        "entrance motion cannot be judged."
    )
    assert not_at_rest(before[-1], found["rest"]), (
        "Every part stood at rest, fully opaque, when Tab was pressed: no entrance was under way."
    )


@then("from the first frame drawn after Tab was pressed, every part stood at its resting place, fully opaque")
def tab_finished_entrance(context: Context) -> None:
    found = context.entrance
    pressed = found["keys"][-1]
    after = [frame for frame in found["frames"] if frame["t"] > pressed + 34]
    assert after, "No frame was drawn after Tab was pressed."
    wrong = [
        (round(frame["t"] - pressed), not_at_rest(frame, found["rest"]))
        for frame in after
        if not_at_rest(frame, found["rest"])
    ]
    assert not wrong, f"The entrance went on after Tab was pressed: {wrong[:5]}"


@then("no part left its resting place or was drawn partly transparent while the parts were watched")
def parts_stayed(context: Context) -> None:
    found = recorded(context)
    wrong = [
        (round(frame["t"] - found["frames"][0]["t"]), not_at_rest(frame, found["rest"]))
        for frame in found["frames"]
        if not_at_rest(frame, found["rest"])
    ]
    assert not wrong, f"Parts moved or faded while they were watched: {wrong[:5]}"


@then("the line showed with all its words in its first frame, fully opaque in every frame")
def line_words_at_once(context: Context) -> None:
    found = wait_for_recording(page(context), context.recording_seconds)
    seen = [frame["line"] for frame in found["frames"] if frame["line"] is not None]
    assert seen, f"The line {context.watched_line!r} was never drawn while it was watched."
    faded = [round(line["opacity"], 3) for line in seen if line["opacity"] < 0.99]
    assert not faded, f"The line was drawn partly transparent: {faded[:5]}"
    context.line_frames = [
        (frame["t"], frame["line"]) for frame in found["frames"] if frame["line"] is not None
    ]


@then("the line rose to its resting place within {seconds:g} seconds of showing, and then stood still")
def line_rose(context: Context, seconds: float) -> None:
    frames = context.line_frames
    first = frames[0][0]
    rest = frames[-1][1]["top"]
    risen = [line["top"] - rest for t, line in frames if t - first <= seconds * 1000]
    assert any(offset >= 2 for offset in risen), (
        f"The line did not rise: in its first {seconds} seconds it stood at most "
        f"{max(risen, default=0):.2f} CSS pixels below its resting place."
    )
    late = [
        (round(t - first), round(line["top"] - rest, 2))
        for t, line in frames
        if t - first > seconds * 1000 and abs(line["top"] - rest) >= STILL_PX
    ]
    assert not late, f"The line was still moving after {seconds} seconds: {late[:5]}"
