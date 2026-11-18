"""Steps that start the tracker from its own folder and use its pages in a browser, at the address
the tracker serves on, http://127.0.0.1:8018 (change spec rules CP-2, CP-3, CP-4 and CP-6)."""

from __future__ import annotations

import re
from contextlib import ExitStack
from pathlib import Path
from urllib.parse import urlsplit

from behave import given, then, when
from behave.runner import Context
from playwright.sync_api import Page, expect
from started_tracker import (
    copy_of_the_tracker_folder,
    put_unreadable_saved_data,
    remove_copy,
    start_tracker,
)
from tracker_browser import browser_page

ADDRESS = "http://127.0.0.1:8018"
PROJECTS_PATH = "/"
ALL_TASKS_PATH = "/tasks"
PEOPLE_PATH = "/people"
NO_SUCH_PATH = "/no-such-page"
PROJECT_PAGE = re.compile(r"/projects/\d+$")
TASK_PAGE = re.compile(r"/tasks/\d+$")
TASKS_OF = re.compile(r"^the Tasks of (?P<project>.+)$")
SUMMARY_OF = re.compile(r"^the Summary of (?P<project>.+)$")
THE_TASK = re.compile(r"^the task (?P<task>.+)$")
FIXED_PAGES = {
    "Projects": PROJECTS_PATH,
    "All tasks": ALL_TASKS_PATH,
    "People": PEOPLE_PATH,
    "an address the tracker does not have": NO_SUCH_PATH,
}


def _page(context: Context) -> Page:
    page: Page = context.page
    return page


def _copy(context: Context) -> None:
    folder = copy_of_the_tracker_folder()
    context.add_cleanup(remove_copy, folder)
    context.folder = folder
    context.projects = {}
    context.tasks = {}
    context.pages_seen = []


def _start(context: Context) -> None:
    folder: Path = context.folder
    tracker = start_tracker(folder)
    context.add_cleanup(tracker.stop)
    context.tracker = tracker


def _open_browser(context: Context) -> None:
    stack = ExitStack()
    context.page = stack.enter_context(browser_page())
    context.add_cleanup(stack.close)


def _go(context: Context, path: str) -> None:
    _page(context).goto(ADDRESS + path)


def _path_of(page: Page) -> str:
    return urlsplit(page.url).path


def _create_project(context: Context, name: str) -> None:
    page = _page(context)
    _go(context, PROJECTS_PATH)
    page.get_by_label("Name", exact=True).fill(name)
    page.get_by_role("button", name="Create", exact=True).click()
    page.wait_for_url(lambda url: PROJECT_PAGE.search(urlsplit(url).path) is not None)
    context.projects[name] = _path_of(page)


def _add_task(context: Context, project: str, title: str) -> None:
    page = _page(context)
    _go(context, context.projects[project])
    page.get_by_label("Title", exact=True).fill(title)
    page.get_by_role("button", name="Add", exact=True).click()
    page.wait_for_url(lambda url: TASK_PAGE.search(urlsplit(url).path) is not None)
    context.tasks[title] = _path_of(page)


def _open_named_page(context: Context, name: str) -> None:
    """Open one of the pages a table names, the way the operator reaches it."""
    page = _page(context)
    if name in FIXED_PAGES:
        _go(context, FIXED_PAGES[name])
    elif found := TASKS_OF.match(name):
        _go(context, context.projects[found["project"]])
    elif found := SUMMARY_OF.match(name):
        _go(context, context.projects[found["project"]])
        page.get_by_role("navigation", name="Project views").get_by_role(
            "link", name="Summary", exact=True
        ).click()
        page.wait_for_load_state()
    elif found := THE_TASK.match(name):
        _go(context, context.tasks[found["task"]])
    else:
        raise AssertionError(f"No step knows how to open the page {name!r}.")


def _header_names(page: Page, name: str) -> None:
    expect(page.get_by_role("banner").get_by_text(name, exact=True)).to_have_count(1)


@given("the tracker is started from its folder on no saved data")
def the_tracker_is_started_on_no_saved_data(context: Context) -> None:
    _copy(context)
    _start(context)
    _open_browser(context)


@given("a copy of the tracker's folder holds saved data that can't be read")
def a_copy_holds_unreadable_saved_data(context: Context) -> None:
    _copy(context)
    put_unreadable_saved_data(context.folder)


@given("the tracker is started from that folder")
def the_tracker_is_started_from_that_folder(context: Context) -> None:
    _start(context)
    _open_browser(context)


@given('a project "{project}" holds a task "{task}"')
def a_project_holds_a_task(context: Context, project: str, task: str) -> None:
    _create_project(context, project)
    _add_task(context, project, task)


@when('the address "{address}" is opened in the browser')
def the_address_is_opened(context: Context, address: str) -> None:
    _page(context).goto(address)


@when('a project named "{project}" is created in the browser')
def a_project_is_created(context: Context, project: str) -> None:
    _create_project(context, project)


@when("the tracker is stopped with Ctrl-C and started again from the same folder")
def the_tracker_is_restarted(context: Context) -> None:
    context.tracker.stop()
    _start(context)


@then('the page is headed "{heading}"')
def the_page_is_headed(context: Context, heading: str) -> None:
    expect(_page(context).get_by_role("heading", level=1)).to_have_text(heading)


@then('the page has the title "{title}"')
def the_page_has_the_title(context: Context, title: str) -> None:
    expect(_page(context)).to_have_title(title)


@then('the page\'s header names "{name}"')
def the_header_names(context: Context, name: str) -> None:
    _header_names(_page(context), name)


@then('the page is drawn with the stylesheet the tracker serves at "{path}"')
def the_page_is_drawn_with_the_stylesheet(context: Context, path: str) -> None:
    rules = _page(context).evaluate(
        """(address) => {
            const sheet = Array.from(document.styleSheets).find((s) => s.href === address);
            if (sheet === undefined) {
                return -1;
            }
            try {
                return sheet.cssRules.length;
            } catch (error) {
                return 0;
            }
        }""",
        ADDRESS + path,
    )
    assert rules != -1, f"the page has no stylesheet from {ADDRESS + path}"
    assert rules > 0, f"the stylesheet from {ADDRESS + path} drew nothing on the page"


@then('each of these pages has its title, and a header that names "{name}":')
def each_page_has_its_title_and_header(context: Context, name: str) -> None:
    page = _page(context)
    for row in context.table:
        _open_named_page(context, row["page"])
        expect(page).to_have_title(row["title"])
        _header_names(page, name)
        context.pages_seen.append((row["page"], page.title(), page.locator("body").inner_text()))


@then('no text the tracker wrote on those pages contains "{word}"')
def no_text_contains(context: Context, word: str) -> None:
    found = [name for name, title, text in context.pages_seen if word in title or word in text]
    assert context.pages_seen, "no page was read"
    assert not found, f"these pages show {word!r}: {found}"


@then('the Projects page lists a project named "{project}"')
def the_projects_page_lists(context: Context, project: str) -> None:
    page = _page(context)
    _go(context, PROJECTS_PATH)
    expect(page.get_by_role("main").get_by_role("link", name=project, exact=True)).to_have_count(1)


@then('the Tasks of "{project}" list the task "{task}" with the status "{status}"')
def the_tasks_list_the_task(context: Context, project: str, task: str, status: str) -> None:
    page = _page(context)
    _go(context, context.projects[project])
    rows = (
        page.get_by_role("main").get_by_role("row").filter(has=page.get_by_text(task, exact=True))
    )
    expect(rows).to_have_count(1)
    expect(rows.get_by_role("cell", name=status, exact=True)).to_have_count(1)
