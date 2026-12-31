"""The steps of the scenarios in which the change in flight stands in *Where the project stands*,
the project screen has four parts, and no walk gets a line of its own (the change request of
`2026-12-31_drop-running-now-from-the-project-screen`, items 1 to 8).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`), and reads the change's lines as `features/change_place.py`
says: drawn, or given only to a screen reader.

The words a step looks for are the ones the request fixes: the change's lines for each answer of
`read_change_step`, "Step: {step name}" with "done" or "running" and "Identified as {run name}" for
a screen reader, the drawn word "{step} done, {step} running · {age}", and "Something shown here
before is no longer given · {age}". The words the scripted server gives are its own.
"""

from __future__ import annotations

import re
import time

from behave import given, then
from behave.runner import Context
from change_place import (
    STANDS,
    drawn_change_lines,
    part_lines,
    part_names,
)
from journey_server_fixture import ScriptedServer
from ka_desk import Desk, new_desk
from motion_page import wait_until
from playwright.sync_api import Page
from reading_lines import is_noted_line, noted

SCREEN_TIMEOUT_MS = 60_000
NEW_THING_TIMEOUT_MS = 10_000
AGE_TIMEOUT_MS = 100_000
TWO_SECONDS_MS = 2_000
POLL_SECONDS = 0.1
NOTED_PREFIX = 'the line noted as "'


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


def _left_of_two_seconds(context: Context) -> int:
    return max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))


def _stands(on: Page) -> list[str]:
    return [line["own"] for line in part_lines(on) or []]


# ---------------------------------------------------------------------------------------------
# Given — what read_change_step and read_walk_states answer


@given('the scripted journey server reads a change with no name as running for "{project}", waiting on')
def server_reads_nameless_change_running(context: Context, project: str) -> None:
    assert context.table is not None
    steps = [{"step": row["step"], "run": row["run"]} for row in context.table]
    server(context).set_change(project, status="running", change=None, steps=steps)


@given('the scripted journey server reads the change "{change}" as having no step pending for "{project}"')
def server_reads_change_nothing_pending(context: Context, change: str, project: str) -> None:
    server(context).set_change(project, status="nothing-pending", change=change)


@given('the scripted journey server reads no change as having a step pending for "{project}"')
def server_reads_nothing_pending_no_change(context: Context, project: str) -> None:
    server(context).set_change(project, status="nothing-pending", change=None)


@given(
    'the scripted journey server reads the walk, the change walk, the owed moves and the product '
    'documents as running for "{project}"'
)
def server_reads_every_walk_running(context: Context, project: str) -> None:
    server(context).set_walks_running(
        project,
        {
            "walk": [{"step": "walk-step-specs", "run": "walk-run-specs"}],
            "change": [{"step": "change-walk-step-design", "run": "change-walk-step-design"}],
            "build-idea": [
                {"step": "owed-step-cut", "run": "owed-step-cut", "row": "3", "move": "Retire the cut seed"}
            ],
            "product-docs": [
                {"step": "docs-step-prd", "run": "docs-step-prd", "document": "PRD-for-the-walk.md"}
            ],
        },
    )


# ---------------------------------------------------------------------------------------------
# Then — the four parts


@then("the project view's parts are these, in this order, and no other")
def parts_are_these(context: Context) -> None:
    assert context.table is not None
    wanted = [row["part"] for row in context.table]
    on = page(context)
    wait_until(
        lambda: part_names(on) == wanted,
        SCREEN_TIMEOUT_MS,
        lambda: f"The project view's parts are {part_names(on)!r}, not {wanted!r}.",
    )


# ---------------------------------------------------------------------------------------------
# Then — the change's lines


def _matches(context: Context, lines: list[str], wanted: list[str]) -> bool:
    if len(lines) != len(wanted):
        return False
    for line, want in zip(lines, wanted):
        if want.startswith(NOTED_PREFIX):
            if not is_noted_line(line, noted(context, want[len(NOTED_PREFIX):-1])):
                return False
        elif line != want:
            return False
    return True


@then("the change's drawn lines read exactly, in order")
def drawn_lines_read(context: Context) -> None:
    assert context.table is not None
    wanted = [row["line"] for row in context.table]
    on = page(context)
    wait_until(
        lambda: _matches(context, drawn_change_lines(on), wanted),
        SCREEN_TIMEOUT_MS,
        lambda: (
            f"The change's drawn lines read {drawn_change_lines(on)!r}, not {wanted!r}. "
            f"{STANDS!r} reads {_stands(on)!r}."
        ),
    )


@then(
    'in "Where the project stands", the line "{line}" stands before every line that holds "{after}", '
    "and after every line that holds one of these"
)
def line_stands_between(context: Context, line: str, after: str) -> None:
    assert context.table is not None
    before = [row["words"] for row in context.table]
    on = page(context)
    wait_until(
        lambda: any(own.startswith(line) for own in _stands(on)),
        SCREEN_TIMEOUT_MS,
        lambda: f"{STANDS!r} draws no line {line!r}: {_stands(on)!r}",
    )
    lines = _stands(on)
    at = next(index for index, own in enumerate(lines) if own.startswith(line))
    earlier = [index for index, own in enumerate(lines) if any(words in own for words in before)]
    later = [index for index, own in enumerate(lines) if after in own]
    assert earlier, f"No line of {STANDS!r} holds any of {before!r}: {lines!r}"
    assert later, f"No line of {STANDS!r} holds {after!r}: {lines!r}"
    assert all(index < at for index in earlier), f"{line!r} does not stand after {before!r}: {lines!r}"
    assert all(index > at for index in later), f"{line!r} does not stand before {after!r}: {lines!r}"


@then('"Where the project stands" shows the path of the change walk\'s state file, with "Copy path"')
def stands_shows_state_file(context: Context) -> None:
    on = page(context)
    path = server(context).shown(
        "{instance_root}/system/logs/chain-{project}-state.json", context.open_project
    )
    section = on.locator("section").filter(
        has=on.get_by_role("heading", name=STANDS, exact=True)
    ).last
    wait_until(
        lambda: path in (section.text_content() or ""),
        SCREEN_TIMEOUT_MS,
        lambda: f"{STANDS!r} does not show {path!r}: {_stands(on)!r}",
    )
    shown = section.get_by_text(path, exact=False).last
    row = shown.locator("xpath=ancestor-or-self::*[.//button or .//*[@role='button']][1]")
    copy = row.get_by_role("button", name=re.compile(r"^(Copy path|Copied)$"))
    assert copy.count() > 0 and copy.first.is_visible(), f'No "Copy path" stands beside {path!r}.'


@then('"Where the project stands" does not yet show "{text}"')
def stands_not_yet(context: Context, text: str) -> None:
    lines = _stands(page(context))
    assert not any(text in own for own in lines), f"{text!r} is shown before its reading answered: {lines!r}"


@then("the screen offers no control that stops a walk")
def no_stop_control(context: Context) -> None:
    on = page(context)
    found = on.evaluate(
        """() => [...document.querySelectorAll('button, [role=button], a[href]')]
            .map((el) => (el.getAttribute('aria-label') || el.textContent || '').trim())
            .filter((name) => /\\bstop\\b/i.test(name))"""
    )
    assert not found, f"The screen offers a control that stops: {found!r}"


# ---------------------------------------------------------------------------------------------
# Then — what the page holds, for the eye or for a screen reader


@then("the page holds none of these words, seen or for a screen reader")
def page_holds_none(context: Context) -> None:
    assert context.table is not None
    on = page(context)
    text = on.evaluate("() => document.body.textContent") + " " + on.title()
    held = [row["words"] for row in context.table if row["words"] in text]
    assert not held, f"The page holds {held!r}."


@then('the page holds no element "{first}" or "{second}"')
def page_holds_no_element(context: Context, first: str, second: str) -> None:
    on = page(context)
    count = on.evaluate(
        "([a, b]) => document.querySelectorAll(`body ${a}, body ${b}`).length", [first, second]
    )
    assert count == 0, f"The page holds {count} element(s) {first!r} or {second!r}."
