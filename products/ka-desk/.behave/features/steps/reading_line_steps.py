"""The steps that list or stop listing `read_change_step` on the scripted journey server, and that
compare the words of a line a scenario noted (the change's spec, CP-574 to CP-581).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`).

The words of the lines that say a reading stopped being given, or is given again, are the change's
text, written by the content seat, so no step names them. A scenario notes such a line's words
without its age, and these steps check only what the spec states can be checked: the two readings'
lines differ, and a line holds none of the words the spec rules out (CP-576, CP-578).
"""
from __future__ import annotations

import re
import time

from behave import given, then, when
from behave.runner import Context
from journey_server_fixture import READ_CHANGE_STEP, READINGS, ScriptedServer
from ka_desk import Desk, new_desk
from playwright.sync_api import Page
from reading_lines import noted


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
