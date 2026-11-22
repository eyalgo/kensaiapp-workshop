"""Unit tests of the served-page verdict the end-to-end run reaches (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-86 (a browser opens the tracker at its own loopback address) are the rules: a page opened
when the document is at the address the leg opened, the status is a success or the browser reports
none, and the body holds something. The verdict reads no title, string or element the tracker
writes.
"""

from __future__ import annotations

from tests.e2e.pages import PROBE, PageReport, page_opened

ADDRESS = "http://127.0.0.1:41234/"


def test_a_200_report_at_the_opened_address_with_content_is_opened():
    assert page_opened(PageReport(ADDRESS, 200, True), ADDRESS)


def test_a_zero_status_report_at_the_opened_address_with_content_is_opened():
    assert page_opened(PageReport(ADDRESS, 0, True), ADDRESS)


def test_a_403_with_no_content_is_not_opened():
    assert not page_opened(PageReport(ADDRESS, 403, False), ADDRESS)


def test_a_403_with_content_is_not_opened():
    assert not page_opened(PageReport(ADDRESS, 403, True), ADDRESS)


def test_chromes_own_error_page_is_not_opened():
    report = PageReport("chrome-error://chromewebdata/", 0, True)
    assert not page_opened(report, ADDRESS)


def test_firefoxs_own_error_page_is_not_opened():
    report = PageReport("about:neterror?e=connectionFailure&u=http%3A//127.0.0.1", 0, True)
    assert not page_opened(report, ADDRESS)


def test_a_report_at_another_address_is_not_opened():
    assert not page_opened(PageReport("http://127.0.0.1:41235/", 200, True), ADDRESS)


def test_a_200_with_no_content_is_not_opened():
    assert not page_opened(PageReport(ADDRESS, 200, False), ADDRESS)


def test_a_report_is_read_from_the_values_the_probe_returns():
    assert PageReport.from_probe([ADDRESS, 200, True]) == PageReport(ADDRESS, 200, True)


def test_the_probe_is_one_returned_expression_that_names_the_three_facts():
    assert PROBE.startswith("return ")
    assert "document.documentURI" in PROBE
    assert "responseStatus" in PROBE
    assert "childNodes" in PROBE
