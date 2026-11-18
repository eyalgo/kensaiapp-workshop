"""Steps that follow the README's commands in a fresh copy of the repository, and read what the
browser then shows (change spec rules CP-40, CP-41, CP-44 and CP-46 of the change that writes the
setup instructions)."""

from __future__ import annotations

import re
from contextlib import ExitStack
from pathlib import Path

from behave import given, then, when
from behave.runner import Context
from playwright.sync_api import Page, expect
from readme_copy import (
    Scratch,
    Terminal,
    clone_as_the_readme_says,
    fresh_copy,
    fresh_copy_commands,
    last_section_commands,
    new_scratch,
    section_commands,
    type_in_a_terminal,
)
from tracker_browser import browser_page

SAVED_DATA_ENDING = ("products", "tracker18", "data")
START_LINE = "The tracker is running. Open {address} in your browser. Saved data is kept at "
PROJECT_LINKS = 'a[href^="/projects/"]'


def _page(context: Context) -> Page:
    page: Page = context.page
    return page


def _scratch(context: Context) -> Scratch:
    scratch = new_scratch()
    context.add_cleanup(scratch.remove)
    context.scratch = scratch
    context.projects = {}
    context.tasks = {}
    context.pages_seen = []
    return scratch


def _open_browser(context: Context) -> None:
    if getattr(context, "page", None) is not None:
        return
    stack = ExitStack()
    context.page = stack.enter_context(browser_page())
    context.add_cleanup(stack.close)


def _type(context: Context, commands: list[str], where: Path) -> Terminal:
    terminal = type_in_a_terminal(commands, where, context.scratch)
    context.add_cleanup(terminal.stop)
    _open_browser(context)
    return terminal


@given("the commands the README gives for a fresh copy are typed in a new directory")
def the_fresh_copy_commands_are_typed(context: Context) -> None:
    scratch = _scratch(context)
    commands = fresh_copy_commands()
    context.copy = clone_as_the_readme_says(scratch, commands[0])
    context.terminal = _type(context, commands[1:], scratch.root)


@given(
    'the tracker they start has said it is running at "{address}", with its saved data inside '
    "the copy"
)
def the_tracker_has_said_it_is_running(context: Context, address: str) -> None:
    terminal: Terminal = context.terminal
    line = terminal.first_line
    start = START_LINE.format(address=address)
    assert line.startswith(start) and line.endswith("."), (
        f"The tracker's first line is not its start line naming {address}: {line!r}"
    )
    location = Path(line[len(start) : -1]).resolve()
    copy = Path(context.copy).resolve()
    assert location.is_relative_to(copy), (
        f"The saved data is kept at {location}, outside the copy at {copy}."
    )
    assert location.parts[-len(SAVED_DATA_ENDING) :] == SAVED_DATA_ENDING, (
        f"The saved data is kept at {location}, not in products/tracker18/data."
    )
    assert terminal.is_running(), "The tracker ended after printing its start line."


@given("a fresh copy of the repository")
def a_fresh_copy_of_the_repository(context: Context) -> None:
    scratch = _scratch(context)
    context.copy = fresh_copy(scratch)


@given('the commands of the README\'s section "{heading}" are typed at the top of the copy')
@when('the commands of the README\'s section "{heading}" are typed again at the top of the copy')
def the_section_commands_are_typed(context: Context, heading: str) -> None:
    context.terminal = _type(context, section_commands(heading), context.copy)


@when(
    'the commands of the README\'s section "{heading}" are typed at the top of the copy, '
    'followed by "{command}"'
)
def the_section_commands_are_typed_then(context: Context, heading: str, command: str) -> None:
    context.terminal = _type(context, [*section_commands(heading), command], context.copy)


@given(
    "the commands of the README's last part are typed in a second terminal at the top of the copy"
)
def the_last_part_commands_are_typed(context: Context) -> None:
    _heading, commands = last_section_commands()
    context.second_terminal = _type(context, commands, context.copy)


@when("the tracker is stopped with Ctrl-C in its terminal")
def the_tracker_is_stopped(context: Context) -> None:
    terminal: Terminal = context.terminal
    terminal.stop()


@then("the page lists no project")
def the_page_lists_no_project(context: Context) -> None:
    expect(_page(context).get_by_role("main").locator(PROJECT_LINKS)).to_have_count(0)


@then('the page shows a sentence that begins "{text}"')
def the_page_shows_a_sentence(context: Context, text: str) -> None:
    sentence = re.compile("^" + re.escape(text))
    expect(_page(context).get_by_role("main").get_by_text(sentence).first).to_be_visible()


@then("the page shows the form that creates a project")
def the_page_shows_the_create_form(context: Context) -> None:
    page = _page(context)
    expect(page.get_by_label("Name", exact=True)).to_be_visible()
    expect(page.get_by_role("button", name="Create", exact=True)).to_be_visible()
