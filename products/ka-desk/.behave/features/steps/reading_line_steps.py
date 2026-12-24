"""The steps of the scenarios in which *Running now* draws a line when the journey server stops
offering `read_change_step` or `read_walk_states`, or offers it again (the change's spec, CP-574 to
CP-581).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`), and reads a line and its mark as `features/change_marks.py`
says.

The words of those lines are the change's text, written by the content seat, so no step names
them. A step finds such a line by where *Running now* draws it (CP-575's order), notes its words
without its age, and finds it again by those words. What a step checks of the words is only what
the spec states can be checked: the two readings' lines differ, a line holds none of the words the
spec rules out and names nothing the journey gives a name to, and it ends with ` · ` and its age,
with no period after it (CP-576, CP-578).
"""

from __future__ import annotations

import re
import time

from behave import given, then, when
from behave.runner import Context
from change_marks import JUST_NOW, banner_text, carries_mark, line_texts
from journey_server_fixture import READ_CHANGE_STEP, READINGS, ScriptedServer
from ka_desk import Desk, new_desk
from motion_page import PART_HEADINGS, wait_until
from playwright.sync_api import Page
from reading_lines import RUNNING_NOW, is_noted_line, note, noted, running_now, words_of

NEW_THING_TIMEOUT_MS = 10_000
AGE_TIMEOUT_MS = 100_000
# A lost server answering again, and the first listing after it, can take this long.
BACK_TIMEOUT_MS = 90_000
POLL_SECONDS = 0.1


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


# ---------------------------------------------------------------------------------------------
# Given and When — what the scripted server lists


@given("the scripted journey server does not list read_change_step")
def server_does_not_list_change_step(context: Context) -> None:
    scripted = server(context)
    scripted.tools = [tool for tool in scripted.tools if tool != READ_CHANGE_STEP]
    scripted.save()


@when("the scripted journey server stops listing read_change_step")
def server_stops_listing_change_step(context: Context) -> None:
    scripted = server(context)
    scripted.tools = [tool for tool in scripted.tools if tool != READ_CHANGE_STEP]
    context.changed_at = time.monotonic()
    scripted.save()


@when("the scripted journey server lists read_change_step again")
def server_lists_change_step_again(context: Context) -> None:
    scripted = server(context)
    listed = set(scripted.tools) | {READ_CHANGE_STEP}
    others = [tool for tool in scripted.tools if tool not in READINGS]
    scripted.tools = [tool for tool in READINGS if tool in listed] + others
    context.changed_at = time.monotonic()
    scripted.save()


@when("the screen's scroll is noted")
def note_scroll(context: Context) -> None:
    context.scroll_before = page(context).evaluate(
        "() => [window.scrollX, window.scrollY, "
        "(document.scrollingElement || document.documentElement).scrollTop]"
    )


# ---------------------------------------------------------------------------------------------
# Then — finding and noting a line of Running now


@then('right after the line "{anchor}", "Running now" draws a line carrying a mark ending "· {age}", noted as "{label}"')
def line_after_noted(context: Context, anchor: str, age: str, label: str) -> None:
    on = page(context)

    def found() -> str | None:
        lines = running_now(on)
        for index, line in enumerate(lines[:-1]):
            if anchor in line and carries_mark(lines[index + 1], age):
                return lines[index + 1]
        return None

    wait_until(
        lambda: found() is not None,
        BACK_TIMEOUT_MS,
        lambda: (
            f'"Running now" draws no line carrying a mark ending "· {age}" right after {anchor!r}: '
            f"{running_now(on)!r}"
        ),
    )
    note(context, label, found())


@then('line {number:d} of "Running now" carries a mark ending "· {age}", noted as "{label}"')
def numbered_line_noted(context: Context, number: int, age: str, label: str) -> None:
    on = page(context)

    def found() -> str | None:
        lines = running_now(on)
        return lines[number - 1] if len(lines) >= number and carries_mark(lines[number - 1], age) else None

    wait_until(
        lambda: found() is not None,
        BACK_TIMEOUT_MS,
        lambda: f'Line {number} of "Running now" carries no mark ending "· {age}": {running_now(on)!r}',
    )
    note(context, label, found())


@then('"Running now" reads these lines, in order')
def running_now_reads(context: Context) -> None:
    assert context.table is not None
    wanted = [row["line"] for row in context.table]
    noted_prefix = 'the line noted as "'
    on = page(context)

    def matches(lines: list[str]) -> bool:
        if len(lines) != len(wanted):
            return False
        for line, want in zip(lines, wanted):
            if want.startswith(noted_prefix):
                if not is_noted_line(line, noted(context, want[len(noted_prefix):-1])):
                    return False
            elif want not in line or carries_mark(line):
                return False
        return True

    wait_until(
        lambda: matches(running_now(on)),
        NEW_THING_TIMEOUT_MS,
        lambda: f'"Running now" reads {running_now(on)!r}, not {wanted!r}',
    )


@then('the line noted as "{label}" in "Running now" still shows, carrying a mark ending "· {age}"')
def noted_line_still_shows(context: Context, label: str, age: str) -> None:
    on = page(context)
    words = noted(context, label)
    timeout = NEW_THING_TIMEOUT_MS if age == JUST_NOW else AGE_TIMEOUT_MS
    wait_until(
        lambda: any(is_noted_line(line, words) and carries_mark(line, age) for line in running_now(on)),
        timeout,
        lambda: f'"Running now" does not show {label!r} ending "· {age}": {running_now(on)!r}',
    )


@then('the line "{text}" in "Running now" still carries a mark, at any age')
def line_still_marked(context: Context, text: str) -> None:
    on = page(context)
    wait_until(
        lambda: any(text in line and carries_mark(line) for line in running_now(on)),
        NEW_THING_TIMEOUT_MS,
        lambda: f'No line of "Running now" holding {text!r} carries a mark: {running_now(on)!r}',
    )


@then('within 10 seconds, "Running now" no longer shows "{text}"')
def running_now_no_longer_shows(context: Context, text: str) -> None:
    on = page(context)
    wait_until(
        lambda: not any(text in line for line in running_now(on)),
        NEW_THING_TIMEOUT_MS,
        lambda: f'"Running now" still shows {text!r}: {running_now(on)!r}',
    )


# ---------------------------------------------------------------------------------------------
# Then — the words of a noted line


@then('the lines noted as "{first}" and "{second}" differ in their words')
def noted_lines_differ(context: Context, first: str, second: str) -> None:
    a, b = noted(context, first), noted(context, second)
    assert a.casefold() != b.casefold(), f"{first!r} and {second!r} read the same: {a!r}"


@then('the line noted as "{label}" holds none of these words, in any case')
def noted_line_holds_none(context: Context, label: str) -> None:
    assert context.table is not None
    words = noted(context, label)
    held = [
        row["word"] for row in context.table
        if re.search(rf"(?<![\w-]){re.escape(row['word'])}(?![\w-])", words, re.IGNORECASE)
    ]
    assert not held, f"{label!r} holds {held!r}: {words!r}"


# ---------------------------------------------------------------------------------------------
# Then — no mark where none belongs


def _marked_in_running_now(on: Page, leave_out: str | None) -> list[str]:
    return [line for line in running_now(on)
            if carries_mark(line) and not (leave_out is not None and words_of(line) == leave_out)]


@then('for {seconds:g} seconds, no line of "Running now" carries a mark')
def running_now_unmarked(context: Context, seconds: float) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        marked = _marked_in_running_now(on, None)
        assert not marked, f'These lines of "Running now" carry a mark: {marked!r}'
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then('for {seconds:g} seconds, no line of "Running now" carries a mark but the line noted as "{label}"')
def running_now_unmarked_but(context: Context, seconds: float, label: str) -> None:
    on = page(context)
    words = noted(context, label)
    deadline = time.monotonic() + seconds
    while True:
        lines = running_now(on)
        assert any(is_noted_line(line, words) for line in lines), (
            f'"Running now" no longer shows {label!r}: {lines!r}'
        )
        marked = _marked_in_running_now(on, words)
        assert not marked, f'These lines of "Running now" carry a mark: {marked!r}'
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then(
    'for {seconds:g} seconds, nothing in the header and no line of the project view carries a mark, '
    'but the line noted as "{label}" in "Running now"'
)
def nothing_marked_but(context: Context, seconds: float, label: str) -> None:
    on = page(context)
    words = noted(context, label)
    deadline = time.monotonic() + seconds
    while True:
        header = banner_text(on)
        assert not carries_mark(header), f"The header carries a mark: {header!r}"
        marked = [
            f"{heading}: {line}"
            for heading in PART_HEADINGS
            for line in line_texts(on, heading)
            if carries_mark(line) and not (heading == RUNNING_NOW and words_of(line) == words)
        ]
        assert not marked, f"These carry a mark: {marked!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)
