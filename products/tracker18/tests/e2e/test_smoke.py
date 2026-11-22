"""The end-to-end smoke test (layer 5): the first page opens in each real browser.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams and QC-86 has a browser open the tracker at its own loopback address. The test runs once
for each browser the machine can drive, passes no Selenium type, names no image or runtime, and
catches nothing: a browser that cannot start fails its test in the fixture that starts it.
"""

from __future__ import annotations

from tests.e2e.legs import DrivenBrowser


def test_the_first_page_opens(browser: DrivenBrowser) -> None:
    browser.open("/")
    assert browser.page_opened()
    assert browser.release
