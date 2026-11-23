"""End-to-end tests of the first path, in each leg's browser against a tracker run as a process
(layer 5).

Checks SRS FR-1, FR-10, FR-11, AC-6, AC-12 and AC-20, and NFDR QC-36 and QC-55. Each test drives
the leg's browser through what the `browser` fixture hands it, and a test that starts a tracker of
its own takes `tracker` or `trackers`. The module names no browser library, image or runtime, and
reads nothing of the machine it runs on, so every test that opens a page runs once in Chrome,
Firefox and WebKit.
"""

from __future__ import annotations

import http.client
import json
import re
import urllib.parse
from pathlib import Path

from tests.e2e.legs import DrivenBrowser
from tests.e2e.targets import css, label, role
from tests.e2e.tracker import StartedTracker, Trackers

HOSTILE = "<b>A&B</b>"
FORM_TYPE = "application/x-www-form-urlencoded"
SAME_ORIGIN = "same-origin"
REQUEST_TIMEOUT_SECONDS = 30
SEE_OTHER = 303
CREATE = role("button", "Create")


def create(browser: DrivenBrowser, address: str, name: str, description: str = "") -> None:
    browser.go(address + "/")
    browser.fill(css("#name"), name)
    browser.fill(css("#description"), description)
    browser.click_to_load(CREATE)


def listed_names(browser: DrivenBrowser, address: str) -> list[str]:
    browser.go(address + "/")
    return browser.texts(css("ul.project-list a"))


def focused_id(browser: DrivenBrowser) -> object:
    return browser.focused_property("id")


def test_the_first_output_is_the_ready_message_address_before_location(
    tracker: StartedTracker,
) -> None:
    """FR-1, QC-55."""
    line = tracker.first_line
    assert line.startswith("The tracker is running.")
    assert tracker.address in line and str(tracker.location) in line
    assert line.index(tracker.address) < line.index(str(tracker.location))
    assert not tracker.address.endswith("/") and not str(tracker.location).endswith("/")


def test_the_first_project_lands_on_its_page_with_spaces_line_break_and_created_line(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-10, FR-11."""
    browser.go(tracker.address + "/")
    browser.expect_contains_text(css("main"), "There are no projects yet.")
    browser.expect_visible(css("#name"))
    create(browser, tracker.address, "  Alpha  ", "line one\nline two")
    assert re.fullmatch(re.escape(tracker.address) + r"/projects/1\?created", browser.address())
    assert browser.text(css("h1")) == "  Alpha  "
    assert browser.text(css("p.description")) == "line one\nline two"
    assert browser.computed_style(css("p.description"), "white-space") == "pre-wrap"
    browser.expect_text(css("#created-line"), "You created '  Alpha  '.")
    browser.expect_text(
        css("p.no-tasks"),
        "This project has no tasks yet. Give the first task a title and press Add.",
    )
    add_form = css("main form[action='/projects/1/tasks']")
    delete_form = css("main form[action='/projects/1/delete']")
    assert browser.count(css("main form")) == 3 and browser.count(add_form) == 1
    assert browser.count(delete_form) == 1
    assert browser.properties_of(css("input").within(add_form), "name") == ["title", "due_date"]
    assert browser.properties_of(css("select").within(add_form), "name") == [
        "priority",
        "assignee",
    ]
    assert browser.texts(css("button").within(add_form)) == ["Add"]
    rename_form = css("main form[action='/projects/1/rename']")
    assert browser.texts(css("button").within(rename_form)) == ["Save"]
    browser.expect_value(label("Project name").within(rename_form), "  Alpha  ")
    assert browser.count(css("textarea")) == 0
    browser.expect_focused(css("h1"))
    assert browser.focused_property("tagName") == "H1"


def test_a_created_project_is_listed_after_a_stop_and_a_start(
    trackers: Trackers, location: Path, browser: DrivenBrowser
) -> None:
    """FR-10, FR-11, AC-6."""
    first = trackers.start(location)
    create(browser, first.address, "Alpha", "x")
    status, stderr = first.stop()
    assert status == 0
    assert "Traceback" not in stderr
    second = trackers.start(location)
    browser.go(second.address + "/")
    browser.expect_texts(css("ul.project-list a"), ["Alpha"])
    browser.expect_texts(css("ul.project-list p.description"), ["x"])


def test_names_list_in_case_blind_order(tracker: StartedTracker, browser: DrivenBrowser) -> None:
    """FR-11."""
    for name in ("beta", "Alpha", "alpha"):
        create(browser, tracker.address, name)
    assert listed_names(browser, tracker.address) == ["Alpha", "alpha", "beta"]


def test_a_refused_name_puts_focus_in_the_name_field_with_the_reason_as_its_description(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-10."""
    create(browser, tracker.address, "Alpha", "first")
    create(browser, tracker.address, "Alpha", "notes")
    browser.expect_focused(css("#name"))
    assert focused_id(browser) == "name"
    reason = browser.rendered_text(css("#name-reason"))
    assert reason.strip()
    browser.expect_description(css("#name"), reason)
    browser.expect_value(css("#name"), "Alpha")
    browser.expect_value(css("#description"), "notes")


def test_a_description_of_4000_characters_with_line_breaks_is_saved_whole(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-10, AC-20. The last characters are typed, so the form's own limit is in play."""
    head = ("x" * 79 + "\n") * 49 + "y" * 70
    tail = "\nabcdefghi"
    expected = head + tail
    assert len(expected) == 4000 and expected.count("\n") == 50
    browser.go(tracker.address + "/")
    browser.fill(css("#name"), "Alpha")
    browser.fill(css("#description"), head)
    browser.type_keys(css("#description"), tail)
    assert browser.value(css("#description")) == expected
    browser.press(css("#description"), "Z")
    assert browser.value(css("#description")) == expected
    browser.click_to_load(CREATE)
    saved = json.loads(tracker.saved_file.read_text(encoding="utf-8"))
    assert saved["projects"][0]["description"] == expected


def _hand_built(
    tracker: StartedTracker, browser: DrivenBrowser, name: str, description: str
) -> str:
    """Send a request the form cannot, and open the address it answers with."""
    before = tracker.saved_file.read_bytes()
    form = urllib.parse.urlencode({"name": name, "description": description}, encoding="utf-8")
    connection = http.client.HTTPConnection(
        tracker.host, tracker.port, timeout=REQUEST_TIMEOUT_SECONDS
    )
    try:
        connection.request(
            "POST",
            "/projects",
            body=form,
            headers={
                "Host": f"{tracker.host}:{tracker.port}",
                "Sec-Fetch-Site": SAME_ORIGIN,
                "Content-Type": FORM_TYPE,
            },
        )
        answer = connection.getresponse()
        status, address = answer.status, answer.getheader("Location")
    finally:
        connection.close()
    assert status == SEE_OTHER
    assert address is not None
    browser.go(tracker.address + address)
    assert tracker.saved_file.read_bytes() == before
    return address


def test_a_hand_built_201_character_name_gets_the_reason_and_none_of_the_text(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-10, AC-12."""
    create(browser, tracker.address, "Alpha", "d")
    sent = "\u00e7" * 201
    address = _hand_built(tracker, browser, sent, "d")
    assert sent[:20] not in address and "%C3%A7" not in address
    browser.expect_focused(css("#name"))
    assert focused_id(browser) == "name"
    assert browser.rendered_text(css("#name-reason")).strip()
    assert "\u00e7" not in browser.content()


def test_a_hand_built_over_long_description_is_refused(
    tracker: StartedTracker, browser: DrivenBrowser
) -> None:
    """FR-10, AC-20, the 4001st character."""
    create(browser, tracker.address, "Alpha", "d")
    sent = "\u00e7" * 4001
    address = _hand_built(tracker, browser, "Beta", sent)
    assert "%C3%A7" not in address
    browser.expect_focused(css("#description"))
    assert focused_id(browser) == "description"
    assert browser.rendered_text(css("#description-reason")).strip()
    assert "\u00e7" not in browser.content()
    browser.expect_value(css("#description"), "")


def test_markup_in_a_name_shows_as_text(tracker: StartedTracker, browser: DrivenBrowser) -> None:
    """FR-10, QC-36."""
    create(browser, tracker.address, HOSTILE, HOSTILE)
    assert browser.text(css("h1")) == HOSTILE
    assert browser.count(css("main b")) == 0
    assert listed_names(browser, tracker.address) == [HOSTILE]
    assert browser.count(css("main b")) == 0


def test_not_found_requests_write_nothing(
    trackers: Trackers, location: Path, browser: DrivenBrowser
) -> None:
    """The saved data is not created, and its bytes stay the same."""
    tracker = trackers.start(location)
    for path in ("/projects/99", "/nowhere"):
        browser.go(tracker.address + path)
    assert not tracker.saved_file.exists()
    create(browser, tracker.address, "Alpha")
    saved = tracker.saved_file.read_bytes()
    for path in ("/projects/99", "/nowhere"):
        browser.go(tracker.address + path)
    assert tracker.saved_file.read_bytes() == saved
