"""End-to-end test of a start on unreadable saved data, in each leg's browser against a tracker
process (layer 5).

Checks SRS FR-1 (the start tells the operator where to open the tracker), FR-4 and AC-7
(unreadable saved data is served as one plain page, left as it was) and NFR-5 (typed text is shown
as text), and NFDR QC-36 and QC-55. The test drives the leg's browser through what the `browser`
fixture hands it. The module names no browser library, image or runtime, and reads nothing of the
machine it runs on, so it runs once in Chrome, Firefox and WebKit.
"""

from __future__ import annotations

from pathlib import Path

from tests.e2e.legs import DrivenBrowser
from tests.e2e.targets import css
from tests.e2e.tracker import Trackers

DAMAGED = b'{"next_project_id": 3, "projects": [ truncated'
HOSTILE_NAME = 'data<&"'
CONTROLS = "a, form, button, input, select, textarea, nav"
HEADING = "The saved data can't be read"
SERVED_UNREADABLE = 503
STYLESHEET_ANSWERED = 200


def test_the_browser_opens_the_unreadable_page_without_controls(
    trackers: Trackers, browser: DrivenBrowser, tmp_path: Path
) -> None:
    """FR-1, FR-4, AC-7, NFR-5, QC-36, QC-55: the first console line, the exact heading and
    location (with `<`, `&` and `"` as text), no link, form or data control, and a stylesheet that
    loads. The document's own 503 is not a failed resource load."""
    location = tmp_path / HOSTILE_NAME
    location.mkdir()
    (location / "tracker.json").write_bytes(DAMAGED)
    tracker = trackers.start(location)
    assert tracker.first_line == (
        f"The tracker couldn't read its saved data at {location.absolute()}, and nothing in it "
        f"was changed. Open {tracker.address} in your browser to read this on a page. To start "
        "fresh on purpose, follow Setting saved data aside in the setup instructions."
    )

    browser.go(tracker.address + "/")
    loads = browser.loads()

    assert loads.document_status == SERVED_UNREADABLE
    browser.expect_text(css("h1"), HEADING)
    browser.expect_count(css("h1"), 1)
    browser.expect_contains_text(css("body"), str(location.absolute()))
    browser.expect_count(css(CONTROLS), 0)
    assert loads.failed == []
    assert loads.answers[tracker.address + "/style.css"] == STYLESHEET_ANSWERED
    assert tracker.stop() == (0, "")
    assert (location / "tracker.json").read_bytes() == DAMAGED
