"""End-to-end tests of adding and editing a task, in each leg's browser against a tracker run as a
process (layer 5).

Checks SRS FR-15 (creating a task), FR-16 (editing its four fields), FR-24 (a due date is a
calendar date), NFR-4 and NFR-5 (typed text is shown as text), and NFDR QC-36. The browser's own
controls are used for the title limit, the date and the keyboard. Each test drives the leg's
browser through what the `browser` fixture hands it. The module names no browser library, image
or runtime, and reads nothing of the machine it runs on, so every test runs once in Chrome,
Firefox and WebKit.
"""

from __future__ import annotations

import json
import re

from tests.e2e.legs import DrivenBrowser
from tests.e2e.targets import css, role
from tests.e2e.tracker import StartedTracker

MARKUP = '<b>A&B</b> "Q"'
TITLE_MAXIMUM = 200
SAVE = role("button", "Save")
ADD = role("button", "Add")


def create_project(browser: DrivenBrowser, address: str, name: str) -> None:
    browser.go(address + "/")
    browser.fill(css("#name"), name)
    browser.click_to_load(role("button", "Create"))


def saved_tasks(tracker: StartedTracker) -> list[dict[str, object]]:
    saved = json.loads(tracker.saved_file.read_text(encoding="utf-8"))
    tasks: list[dict[str, object]] = saved["tasks"]
    return tasks


def add_task_through_page(browser: DrivenBrowser, address: str, title: str) -> None:
    create_project(browser, address, "Alpha")
    browser.fill(css("#task-title"), title)
    browser.click_to_load(ADD)


def test_browser_task_title_limit_and_native_date(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-15, FR-24: ordinary typing stops at the 201st character."""
    create_project(browser, tracker.address, "Alpha")
    typed = "t" * (TITLE_MAXIMUM - 1)
    title = css("#task-title")
    browser.fill(title, typed)
    browser.type_keys(title, "uv")
    assert browser.value(title) == typed + "u"
    browser.press(title, "Z")
    assert browser.value(title) == typed + "u"
    assert len(browser.value(title)) == TITLE_MAXIMUM
    due_date = css("#task-due-date")
    browser.fill(due_date, "2026-12-01")
    assert browser.value(due_date) == "2026-12-01"
    assert browser.property_of(due_date, "type") == "date"
    browser.click_to_load(ADD)
    assert re.fullmatch(re.escape(tracker.address) + r"/tasks/1\?added", browser.address())
    (task,) = saved_tasks(tracker)
    assert task["title"] == typed + "u" and task["due_date"] == "2026-12-01"
    assert task["priority"] == "medium" and task["assignee"] is None


def test_browser_added_task_has_heading_focus_and_description(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-15: a keyboard add lands with the heading focused and described."""
    create_project(browser, tracker.address, "Alpha")
    browser.fill(css("#task-title"), "  Set up CI  ")
    browser.press_to_load(css("#task-title"), "Enter")
    heading = css("main h1")
    browser.expect_focused(heading)
    browser.expect_text(heading, "  Set up CI  ")
    browser.expect_description(heading, "You added '  Set up CI  '.")
    assert browser.focused_property("id") == ""
    line = css("#added-line")
    browser.expect_text(line, "You added '  Set up CI  '.")
    assert browser.is_focused(line) is False
    browser.reload()
    browser.expect_count(css("#added-line"), 1)
    browser.go(tracker.address + "/tasks/1")
    browser.expect_count(css("#added-line"), 0)
    assert browser.focused_property("tagName") == "BODY"


def test_browser_task_markup_title_is_literal_on_task_and_project(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-15, NFR-5, QC-36: markup in a title is text on the task, the list and the link."""
    create_project(browser, tracker.address, "Alpha")
    browser.fill(css("#task-title"), MARKUP)
    browser.click_to_load(ADD)
    assert browser.text(css("main h1")) == MARKUP
    assert browser.title() == f"{MARKUP} - tracker18"
    assert browser.count(css("main b")) == 0
    browser.click_to_load(role("link", "Projects"))
    browser.click_to_load(role("link", "Alpha"))
    link = css("table a")
    assert browser.text(link) == MARKUP
    assert browser.attribute(link, "aria-label") == f"{MARKUP}, number 1 on the task list"
    assert browser.count(css("main b")) == 0
    browser.click_to_load(link)
    assert re.fullmatch(re.escape(tracker.address) + r"/tasks/1", browser.address())
    assert browser.text(css("main h1")) == MARKUP
    assert browser.count(css("main b")) == 0
    browser.expect_no_text(css("main"), "You added")


def test_browser_edit_title_is_literal_on_task_and_project(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-16, NFR-5, QC-36: markup in an edited title is text on the task, form and list."""
    add_task_through_page(browser, tracker.address, "Plain")
    browser.fill(css("#edit-title"), MARKUP)
    browser.click_to_load(SAVE)
    assert re.fullmatch(re.escape(tracker.address) + r"/tasks/1\?saved", browser.address())
    assert browser.text(css("main h1")) == MARKUP
    assert browser.value(css("#edit-title")) == MARKUP
    assert browser.title() == f"{MARKUP} - tracker18"
    assert browser.count(css("main b")) == 0
    browser.expect_description(css("main h1"), f"You saved changes to '{MARKUP}'.")
    assert saved_tasks(tracker)[0]["title"] == MARKUP
    browser.click_to_load(role("link", "Projects"))
    browser.click_to_load(role("link", "Alpha"))
    link = css("table a")
    assert browser.text(link) == MARKUP
    assert browser.count(css("main b")) == 0


def test_browser_edit_controls_and_keyboard_focus(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-16, FR-24: the browser's own controls, and where focus lands."""
    add_task_through_page(browser, tracker.address, "Task")
    typed = "t" * (TITLE_MAXIMUM - 1)
    title = css("#edit-title")
    due_date = css("#edit-due-date")
    browser.fill(title, typed)
    browser.type_keys(title, "uv")
    assert browser.value(title) == typed + "u"
    browser.fill(due_date, "2026-12-01")
    assert browser.property_of(due_date, "type") == "date"
    browser.press_to_load(title, "Enter")
    browser.expect_focused(css("main h1"))
    browser.expect_description(css("main h1"), f"You saved changes to '{typed}u'.")
    assert browser.value(due_date) == "2026-12-01"
    assert saved_tasks(tracker)[0]["due_date"] == "2026-12-01"
    browser.fill(due_date, "")
    browser.fill(title, "")
    browser.press_to_load(SAVE, "Enter")
    browser.expect_focused(title)
    browser.expect_description(title, "A task needs a title. Type one.")
    assert browser.value(due_date) == ""
    assert saved_tasks(tracker)[0]["due_date"] == "2026-12-01"
    browser.fill(title, "Fixed")
    browser.click_to_load(SAVE)
    assert (
        saved_tasks(tracker)[0]["title"] == "Fixed" and saved_tasks(tracker)[0]["due_date"] is None
    )
