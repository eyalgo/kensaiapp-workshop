"""The steps that read what a screen reader is given for each step of the change in flight: "Step:
{step name}" with "done" or "running", and "Identified as {run name}", in lines that take no space,
no focus and no Tab stop (the change request of
`2026-12-31_drop-running-now-from-the-project-screen`, item 4). The lines are read as
`features/change_place.py` says, and the shared helpers are `features/steps/change_place_steps.py`'s.
"""

from __future__ import annotations

import re
import time

from behave import then
from behave.runner import Context
from change_marks import AGE, OWN_TEXT_JS, PART_OF_JS
from change_place import (
    RUN_LINE,
    STANDS,
    STEP_LINE,
    change_lines,
)
from motion_page import wait_until
from playwright.sync_api import Page
from change_place_steps import (
    NEW_THING_TIMEOUT_MS,
    POLL_SECONDS,
    SCREEN_TIMEOUT_MS,
    _left_of_two_seconds,
    page,
)

# ---------------------------------------------------------------------------------------------
# Then — what a screen reader is given for each step


# A mark, or an "Old · read at" mark, that a line given to a screen reader may end with.
_TRAILING_MARK = re.compile(rf"(?:\s+[^\W\d_]+ · {AGE}|\s+Old · read at .*)$")


def _steps_heard(on: Page) -> list[dict]:
    """Each step a screen reader is given among the change's lines, in order: its name, the state
    word on its line, and the run named on the line under it, if any."""
    found: list[dict] = []
    for line in change_lines(on):
        if not line["heard"]:
            continue
        own = line["own"]
        if own.startswith(STEP_LINE):
            rest = _TRAILING_MARK.sub("", own[len(STEP_LINE):])
            state = None
            for word in ("done", "running"):
                if rest.endswith(" " + word):
                    state, rest = word, rest[: -len(word) - 1]
                    break
            found.append({"step": rest.strip(), "state": state, "run": ""})
        elif own.startswith(RUN_LINE) and found:
            found[-1]["run"] = own[len(RUN_LINE):].strip()
    return found


def _wanted_steps(context: Context) -> list[dict]:
    assert context.table is not None
    return [{"step": row["step"], "state": row["state"], "run": row["run"]} for row in context.table]


def _wait_for_steps(context: Context, timeout_ms: int) -> None:
    on = page(context)
    wanted = _wanted_steps(context)
    wait_until(
        lambda: _steps_heard(on) == wanted,
        timeout_ms,
        lambda: (
            f"A screen reader is given {_steps_heard(on)!r}, not {wanted!r}. "
            f"The change's lines read {[line['own'] for line in change_lines(on)]!r}."
        ),
    )


@then("a screen reader is given these steps among the change's lines, in this order")
def steps_heard(context: Context) -> None:
    _wait_for_steps(context, NEW_THING_TIMEOUT_MS)


@then("within 2 seconds, a screen reader is given these steps among the change's lines, in this order")
def steps_heard_within_two_seconds(context: Context) -> None:
    _wait_for_steps(context, _left_of_two_seconds(context))


@then("a screen reader is given no step among the change's lines")
def no_step_heard(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: bool(change_lines(on)) and not _steps_heard(on),
        NEW_THING_TIMEOUT_MS,
        lambda: f"A screen reader is given {_steps_heard(on)!r} among the change's lines.",
    )


def _state_of(on: Page, step: str) -> list[str | None]:
    return [heard["state"] for heard in _steps_heard(on) if heard["step"] == step]


@then('a screen reader is given "{text}" among the change\'s lines')
def text_heard(context: Context, text: str) -> None:
    on = page(context)
    wait_until(
        lambda: any(text in line["own"] for line in change_lines(on) if line["heard"]),
        SCREEN_TIMEOUT_MS,
        lambda: f"No line of the change a screen reader is given holds {text!r}: "
        f"{[line['own'] for line in change_lines(on)]!r}",
    )


@then('for {seconds:g} seconds, a screen reader is not given the step "{step}" as "done"')
def step_not_done_for(context: Context, seconds: float, step: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        states = _state_of(on, step)
        assert "done" not in states, f"A screen reader is given {step!r} as done: {_steps_heard(on)!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then('for {seconds:g} seconds, a screen reader is still given the step "{step}" as "done"')
def step_still_done_for(context: Context, seconds: float, step: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        states = _state_of(on, step)
        assert states == ["done"], f"A screen reader is not given {step!r} as done: {_steps_heard(on)!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


_SPACE_AND_FOCUS_JS = """(heading) => {
    const partOf = """ + PART_OF_JS + """;
    const ownText = """ + OWN_TEXT_JS + """;
    const section = partOf(heading);
    if (!section) return null;
    const before = document.activeElement;
    const wrong = [];
    for (const item of section.querySelectorAll('li')) {
        const own = ownText(item);
        if (!own.startsWith('Step: ') && !own.startsWith('Identified as ')) continue;
        const box = item.getBoundingClientRect();
        if (box.height > 1) wrong.push(`${own}: takes ${box.height} CSS pixels of height`);
        for (const el of [item, ...item.querySelectorAll('*')]) {
            if (el.closest('li') !== item) continue;
            if (el.tabIndex >= 0 && el.hasAttribute('tabindex')) wrong.push(`${own}: a Tab stop`);
            if (el.matches('button, a[href], input, select, textarea, [contenteditable=true]')) {
                wrong.push(`${own}: holds a control`);
            }
            el.focus({preventScroll: true});
            if (document.activeElement === el) wrong.push(`${own}: takes focus`);
        }
    }
    if (before && before.focus) before.focus({preventScroll: true});
    return wrong;
}"""


@then(
    "every line of a step or its run among the change's lines takes no space on the screen, takes no "
    "focus and is no Tab stop"
)
def step_lines_take_nothing(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: any(line["own"].startswith(STEP_LINE) for line in change_lines(on)),
        SCREEN_TIMEOUT_MS,
        lambda: f"The change's lines give no step: {[line['own'] for line in change_lines(on)]!r}",
    )
    wrong = on.evaluate(_SPACE_AND_FOCUS_JS, STANDS)
    assert wrong is not None, f"No part is headed {STANDS!r}."
    assert not wrong, f"Lines of a step or its run take space or focus: {wrong!r}"


@then("no line of a step or its run among the change's lines is drawn")
def step_lines_not_drawn(context: Context) -> None:
    drawn = [
        line["own"] for line in change_lines(page(context))
        if line["drawn"] and line["own"].startswith((STEP_LINE, RUN_LINE))
    ]
    assert not drawn, f"These lines of a step or its run are drawn: {drawn!r}"
