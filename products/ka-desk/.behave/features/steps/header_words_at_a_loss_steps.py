"""The steps of the scenarios in which the header and the window's title keep, through a lost
journey server, the words the header read just before the loss, and in which a loss met by the
reading that opens a project shows on the open project at once (the change's spec, CP-612 to
CP-618).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). A step looks at what the page shows and at the window's
title, and names no module and no function of ka-desk's code.

The words a step names are the ones the spec pins: the header's state words "Walk running" and
"State cannot be shown yet", the old mark "Old", the window's title in the forms CP-613 quotes,
"Resting", "Not read yet" and "Project name".
"""

from __future__ import annotations

import time

from behave import given, then, when
from behave.runner import Context
from journey_server_fixture import ScriptedServer
from ka_desk import Desk, new_desk
from playwright.sync_api import Locator, Page
from scripted_journey_server import READ_JOURNEY

PROJECT_NAME = "Project name"
POLL_SECONDS = 0.1
# Longer than any deadline ka-desk may set on a reading, so the reading goes unanswered.
NEVER_IN_TIME_SECONDS = 120
# The opening waits for its reading's answer until ka-desk gives up on it, then ends.
OPENING_END_TIMEOUT_SECONDS = 60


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


def banner(on: Page) -> Locator:
    return on.get_by_role("banner").first


def field(on: Page) -> Locator:
    return on.get_by_role("textbox", name=PROJECT_NAME).first


# ---------------------------------------------------------------------------------------------
# Given


@given('the scripted journey server never answers read_journey for "{project}" in time')
def never_answers_journey_in_time(context: Context, project: str) -> None:
    server(context).set_delay(project, READ_JOURNEY, NEVER_IN_TIME_SECONDS)


# ---------------------------------------------------------------------------------------------
# When


TITLE_WATCH_JS = """() => {
    window.__kaDeskTitlesSeen = [document.title];
    const note = () => {
        const seen = window.__kaDeskTitlesSeen;
        if (seen[seen.length - 1] !== document.title) seen.push(document.title);
    };
    new MutationObserver(note).observe(document.documentElement,
        {subtree: true, childList: true, characterData: true});
    const frame = () => { note(); requestAnimationFrame(frame); };
    requestAnimationFrame(frame);
    return true;
}"""


@when("the window's title is watched from now on")
def watch_title(context: Context) -> None:
    page(context).evaluate(TITLE_WATCH_JS)


# ---------------------------------------------------------------------------------------------
# Then


@then('for {seconds:g} seconds, neither the header nor the window\'s title reads "{text}"')
def neither_header_nor_title_reads(context: Context, seconds: float, text: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        header = banner(on).inner_text()
        assert text not in header, f"The header reads {text!r}: {header!r}"
        assert text not in on.title(), f"The window's title reads {text!r}: {on.title()!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then('neither the header nor the window\'s title reads "{first}" or "{second}"')
def neither_reads_either(context: Context, first: str, second: str) -> None:
    on = page(context)
    for text in (banner(on).inner_text(), on.title()):
        for word in (first, second):
            assert word not in text, f"{word!r} is shown: {text!r}"


@then('within {seconds:g} seconds, the window\'s title read exactly "{title}" while it was watched')
def title_read_while_watched(context: Context, seconds: float, title: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        seen = on.evaluate("() => window.__kaDeskTitlesSeen || null")
        assert seen is not None, "The window's title was not watched."
        if title in seen:
            return
        if time.monotonic() >= deadline:
            raise AssertionError(
                f"The window's title never read {title!r} while it was watched: {seen!r}"
            )
        time.sleep(POLL_SECONDS)


@then(
    'once the opening of "{project}" has ended, the project view is still on "{open_project}", '
    'and the "Project name" field holds "{text}", with focus in it'
)
def opening_ended_on_open_project(
    context: Context, project: str, open_project: str, text: str
) -> None:
    on = page(context)
    scripted = server(context)

    def asked() -> bool:
        return any(
            call.get("name") == READ_JOURNEY
            and (call.get("arguments") or {}).get("project") == project
            for call in scripted.tool_calls()
        )

    deadline = time.monotonic() + OPENING_END_TIMEOUT_SECONDS
    while not asked():
        assert time.monotonic() < deadline, f"read_journey was never asked for {project!r}."
        time.sleep(POLL_SECONDS)
    asked_at = time.monotonic()
    # The opening ends when ka-desk gives up on the reading; until then nothing is decided.
    # Wait until a newer listing has been asked of the server after the reading, which ka-desk
    # does only once the reading has let the core go.
    calls_at_ask = len(scripted.calls())
    while len(scripted.calls()) <= calls_at_ask:
        assert time.monotonic() - asked_at < OPENING_END_TIMEOUT_SECONDS, (
            f"The opening of {project!r} never ended."
        )
        time.sleep(POLL_SECONDS)
    time.sleep(1)
    header = banner(on).inner_text()
    assert open_project in header, f"The header no longer names {open_project!r}: {header!r}"
    assert project not in header, f"The header names {project!r}: {header!r}"
    assert project not in on.title(), f"The window's title names {project!r}: {on.title()!r}"
    assert field(on).is_visible(), 'The "Project name" field is gone.'
    value = field(on).input_value()
    assert value == text, f'The "Project name" field holds {value!r}, not {text!r}.'
    focused = field(on).evaluate("(element) => element === document.activeElement")
    assert focused, 'Focus is not in the "Project name" field.'
