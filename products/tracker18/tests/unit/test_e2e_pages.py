"""Unit tests of the served-page verdict the end-to-end run reaches (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-86 (a browser opens the tracker at its own loopback address) are the rules: a page opened
when the document is at the address the leg opened, the status is a success or the browser reports
none, and the body holds something. The verdict reads no title, string or element the tracker
writes.

The page's own loads are read the same way: as plain values a browser reported, with `None` where
it reported no status, so no load is passed or failed by a guess. The port's new steps each raise
`NotImplementedError` until an adapter implements them.

The answer page a loading step waits for is told the same way: the two in-page scripts return five
plain values about the document, and a reading replaces the marked one only when it is another
document at the marked one's origin, finished loading and without the mark.
"""

from __future__ import annotations

import pytest

from tests.e2e.pages import (
    BARE_PAGE_SCRIPT,
    FILL_SCRIPT,
    LOADS_PROBE,
    MARK_PROPERTY,
    MARK_SCRIPT,
    NAMED_RESOURCES_SCRIPT,
    PROBE,
    READING_SCRIPT,
    START_BUTTON,
    START_BUTTON_ID,
    START_PRESS_PROPERTY,
    START_PRESS_SCRIPT,
    BrowserSession,
    DocumentReading,
    PageLoads,
    PageReport,
    ReportedLoads,
    page_opened,
)
from tests.e2e.targets import CSS, css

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


DOCUMENT = "http://127.0.0.1:41234/"
STYLE = "http://127.0.0.1:41234/style.css"
SCRIPT = "http://127.0.0.1:41234/app.js"
IMAGE = "http://127.0.0.1:41234/logo.png"


def test_page_loads_keep_statuses_as_reported_and_key_answers_by_full_address():
    loads = PageLoads.from_reports(
        document_status=200,
        answers={STYLE: 200, IMAGE: 404},
        reported_failed=[],
        named=[STYLE, IMAGE],
    )
    assert loads.document_status == 200
    assert loads.answers == {STYLE: 200, IMAGE: 404}
    assert loads.failed == []


def test_an_unreported_status_is_none_never_zero_and_never_a_pass():
    loads = PageLoads.from_reports(
        document_status=None, answers={STYLE: None}, reported_failed=[], named=[STYLE]
    )
    assert loads.document_status is None
    assert loads.answers == {STYLE: None}
    assert loads.answers[STYLE] != 0
    assert loads.answers[STYLE] != 200


def test_a_load_reported_failed_with_no_answer_is_failed():
    loads = PageLoads.from_reports(
        document_status=200, answers={}, reported_failed=[SCRIPT], named=[]
    )
    assert loads.failed == [SCRIPT]


def test_a_load_reported_failed_that_was_also_answered_is_not_failed():
    loads = PageLoads.from_reports(
        document_status=200, answers={STYLE: 404}, reported_failed=[STYLE], named=[STYLE]
    )
    assert loads.failed == []


def test_a_named_resource_with_no_load_reported_is_failed():
    loads = PageLoads.from_reports(
        document_status=200, answers={STYLE: 200}, reported_failed=[], named=[STYLE, IMAGE]
    )
    assert loads.failed == [IMAGE]


def test_a_404_answer_and_the_documents_own_503_are_not_failed():
    loads = PageLoads.from_reports(
        document_status=503, answers={STYLE: 404}, reported_failed=[], named=[STYLE]
    )
    assert loads.failed == []
    assert loads.document_status == 503


def test_each_failure_is_listed_once_reported_failures_first_then_named_resources():
    loads = PageLoads.from_reports(
        document_status=200,
        answers={STYLE: 200},
        reported_failed=[SCRIPT, SCRIPT],
        named=[IMAGE, SCRIPT, STYLE, IMAGE],
    )
    assert loads.failed == [SCRIPT, IMAGE]


def test_page_loads_are_frozen():
    loads = PageLoads.from_reports(document_status=200, answers={}, reported_failed=[], named=[])
    with pytest.raises(AttributeError):
        loads.document_status = 500  # type: ignore[misc]


def test_from_probe_reads_the_three_lists_of_loads_probe_and_a_timing_entry_with_status_0_is_a_reported_failure():
    missing = "http://127.0.0.1:41234/missing.css"
    loads = PageLoads.from_probe(
        [
            [[DOCUMENT, 503]],
            [[STYLE, 200], [SCRIPT, 0], [IMAGE, None]],
            [STYLE, SCRIPT, IMAGE, missing],
        ]
    )
    assert loads.document_status == 503
    assert loads.answers == {STYLE: 200, IMAGE: None}
    assert loads.failed == [SCRIPT, missing]


def test_from_probe_gives_no_status_for_a_document_the_browser_reported_none_for():
    assert PageLoads.from_probe([[[DOCUMENT, None]], [], []]).document_status is None
    assert PageLoads.from_probe([[], [], []]).document_status is None


def test_loads_probe_reads_the_browsers_own_timing_entries_and_the_names_in_the_document():
    assert LOADS_PROBE.lstrip().startswith(("return", "const", "function", "var", "let"))
    for part in ("'navigation'", "'resource'", "responseStatus", "link[href]", "script[src]"):
        assert part in LOADS_PROBE
    assert "img[src]" in LOADS_PROBE
    assert "fetch(" not in LOADS_PROBE
    assert "XMLHttpRequest" not in LOADS_PROBE


def test_named_resources_script_is_the_names_alone():
    for part in ("link[href]", "script[src]", "img[src]"):
        assert part in NAMED_RESOURCES_SCRIPT
    assert "performance" not in NAMED_RESOURCES_SCRIPT


def test_reported_loads_keeps_only_the_loads_after_the_last_navigation_started():
    reported = ReportedLoads()
    reported.navigation_started()
    reported.answered(DOCUMENT, 200, is_document=True)
    reported.answered(STYLE, 200, is_document=False)
    reported.failed(SCRIPT)
    reported.navigation_started()
    reported.answered(IMAGE, 200, is_document=False)
    loads = reported.loads([])
    assert loads.answers == {IMAGE: 200}
    assert loads.failed == []
    assert loads.document_status is None


def test_reported_loads_takes_the_documents_status_from_the_answer_marked_as_the_documents_and_gives_none_before_any_answer():
    reported = ReportedLoads()
    reported.navigation_started()
    assert reported.loads([]).document_status is None
    reported.answered(STYLE, 200, is_document=False)
    assert reported.loads([]).document_status is None
    reported.answered(DOCUMENT, 503, is_document=True)
    loads = reported.loads([STYLE])
    assert loads.document_status == 503
    assert loads.answers == {STYLE: 200}


def test_reported_loads_reads_a_failed_request_that_was_also_answered_as_answered():
    reported = ReportedLoads()
    reported.navigation_started()
    reported.answered(STYLE, 404, is_document=False)
    reported.failed(STYLE)
    assert reported.loads([STYLE]).failed == []


def test_reported_loads_fails_a_named_resource_it_was_told_nothing_of():
    reported = ReportedLoads()
    reported.navigation_started()
    reported.answered(DOCUMENT, 200, is_document=True)
    assert reported.loads([STYLE]).failed == [STYLE]


@pytest.mark.parametrize(
    "step",
    [
        lambda session: session.reload(),
        lambda session: session.address(),
        lambda session: session.title(),
        lambda session: session.content(),
        lambda session: session.count(css("li")),
        lambda session: session.texts(css("li")),
        lambda session: session.rendered_texts(css("li")),
        lambda session: session.dom_properties(css("li"), "id"),
        lambda session: session.value(css("input")),
        lambda session: session.dom_attribute(css("input"), "maxlength"),
        lambda session: session.computed_style(css("main"), "display"),
        lambda session: session.visible(css("main")),
        lambda session: session.focused(css("input")),
        lambda session: session.description(css("input")),
        lambda session: session.focused_property("tagName"),
        lambda session: session.loads(),
        lambda session: session.fill(css("input"), "Alpha"),
        lambda session: session.type_keys(css("input"), "Alpha"),
        lambda session: session.press(css("input"), "Enter"),
        lambda session: session.click(css("button")),
        lambda session: session.mark_document(1),
        lambda session: session.document_replaced(1),
        lambda session: session.hold_bare_page(),
        lambda session: session.start_press_reached(),
    ],
    ids=lambda step: "step",
)
def test_each_new_session_method_raises_not_implemented_on_the_port(step):
    with pytest.raises(NotImplementedError):
        step(BrowserSession())


def test_the_port_names_every_new_method_once():
    names = {
        "reload", "address", "title", "content", "count", "texts", "rendered_texts",
        "dom_properties", "value", "dom_attribute", "computed_style", "visible", "focused",
        "description", "focused_property", "loads", "fill", "type_keys", "press", "click",
        "mark_document", "document_replaced", "hold_bare_page", "start_press_reached",
    }  # fmt: skip
    assert names <= set(dir(BrowserSession))


def test_the_start_button_is_a_css_target():
    assert START_BUTTON.kind is CSS


def test_the_bare_page_script_names_no_address_and_neither_clicks_nor_dispatches():
    for forbidden in ("http", "src", "href", ".click(", "dispatchEvent"):
        assert forbidden not in BARE_PAGE_SCRIPT


def test_the_start_button_selects_the_button_the_bare_page_script_makes():
    assert START_BUTTON.text == f"#{START_BUTTON_ID}"
    assert f"'{START_BUTTON_ID}'" in BARE_PAGE_SCRIPT


def test_the_bare_page_script_clears_the_press_and_counts_only_a_trusted_one_on_its_button():
    assert f"window.{START_PRESS_PROPERTY} = false;" in BARE_PAGE_SCRIPT
    assert "event.isTrusted && event.target === button" in BARE_PAGE_SCRIPT
    assert f"window.{START_PRESS_PROPERTY} === true" in START_PRESS_SCRIPT


def test_the_start_press_script_reads_a_strict_true():
    assert START_PRESS_SCRIPT.rstrip().rstrip(";").endswith("=== true")
    assert ".click(" not in START_PRESS_SCRIPT
    assert "dispatchEvent" not in START_PRESS_SCRIPT


def test_the_fill_script_has_the_field_read_its_validity_again_after_the_value_is_set():
    """WebKit keeps an emptied date field invalid for its form until its validity is set again."""
    value_set = FILL_SCRIPT.index("descriptor.set.call(element, arguments[1]);")
    validity_set = FILL_SCRIPT.index("element.setCustomValidity('');")
    assert value_set < validity_set < FILL_SCRIPT.index("dispatchEvent(new Event('input'")


MARKED = DocumentReading(ADDRESS, 1000.5, True, True, True)
ANOTHER_PORT = "http://127.0.0.1:41235/"


def a_reading(
    address=ADDRESS, time_origin=2000.5, complete=True, load_ended=True, holds_mark=False
):
    """A document that is not the marked one, unless a test changes what it names."""
    return DocumentReading(address, time_origin, complete, load_ended, holds_mark)


def test_a_reading_is_read_from_five_values_in_order():
    reading = DocumentReading.from_probe([ADDRESS, 12.5, True, False, True])
    assert reading == DocumentReading(ADDRESS, 12.5, True, False, True)


@pytest.mark.parametrize(
    "answer",
    [None, [ADDRESS, 1.0, True, True], [ADDRESS, 1.0, True, True, False, 7], "abcde"],
    ids=["none", "four-values", "six-values", "a-string"],
)
def test_an_answer_that_is_not_five_values_is_no_reading(answer):
    assert DocumentReading.from_probe(answer) is None


def test_a_five_value_answer_with_a_time_origin_that_is_not_a_number_is_no_reading():
    assert DocumentReading.from_probe([ADDRESS, "soon", True, True, False]) is None


def test_a_document_with_another_time_origin_at_the_marked_origin_replaces():
    assert a_reading(address=f"{ADDRESS}projects/1?created").replaces(MARKED) is True


def test_a_document_at_the_same_address_as_the_marked_one_replaces():
    assert a_reading(address=MARKED.address).replaces(MARKED) is True


def test_the_old_page_torn_down_does_not_replace():
    assert a_reading(time_origin=MARKED.time_origin).replaces(MARKED) is False


def test_the_marked_time_origin_holding_the_mark_does_not_replace():
    assert a_reading(time_origin=MARKED.time_origin, holds_mark=True).replaces(MARKED) is False


def test_a_document_between_the_old_page_and_the_answer_page_does_not_replace():
    assert a_reading(address="about:blank").replaces(MARKED) is False


def test_the_browsers_own_error_document_does_not_replace():
    assert a_reading(address="chrome-error://chromewebdata/").replaces(MARKED) is False


def test_a_document_at_another_port_does_not_replace():
    assert a_reading(address=ANOTHER_PORT).replaces(MARKED) is False


def test_a_document_that_is_not_complete_does_not_replace():
    assert a_reading(complete=False).replaces(MARKED) is False


def test_a_complete_document_whose_load_has_not_ended_does_not_replace():
    assert a_reading(load_ended=False).replaces(MARKED) is False


def test_a_document_holding_the_mark_does_not_replace():
    assert a_reading(holds_mark=True).replaces(MARKED) is False


READING_IN_ORDER = (
    "document.documentURI",
    "performance.timeOrigin",
    "document.readyState === 'complete'",
    "(performance.getEntriesByType('navigation')[0] || {}).loadEventEnd || 0) > 0",
    f"window.{MARK_PROPERTY} === arguments[0]",
)


def test_the_reading_script_returns_the_five_values_in_the_order_a_reading_reads_them():
    positions = [READING_SCRIPT.index(value) for value in READING_IN_ORDER]
    assert READING_SCRIPT.startswith("return [")
    assert positions == sorted(positions)


def test_the_reading_script_reads_the_mark_and_never_sets_it():
    assert f"window.{MARK_PROPERTY} = " not in READING_SCRIPT


def test_the_mark_script_sets_the_mark_and_then_returns_the_reading_of_that_document():
    assert MARK_SCRIPT.startswith(f"window.{MARK_PROPERTY} = arguments[0];")
    assert MARK_SCRIPT.endswith(READING_SCRIPT)


def test_a_reading_is_read_from_a_tuple_of_five_values():
    reading = DocumentReading.from_probe((ADDRESS, 12.5, True, False, True))
    assert reading == DocumentReading(ADDRESS, 12.5, True, False, True)


def test_a_whole_number_time_origin_is_read_as_a_number():
    reading = DocumentReading.from_probe([ADDRESS, 1795561376194, True, True, False])
    assert reading == DocumentReading(ADDRESS, 1795561376194.0, True, True, False)


def test_a_five_value_answer_with_a_true_or_false_time_origin_is_no_reading():
    assert DocumentReading.from_probe([ADDRESS, True, True, True, False]) is None
