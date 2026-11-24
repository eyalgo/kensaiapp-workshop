"""The harness's one port, and the values and scripts both adapters share, with no library.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, and QC-86 has a browser open the tracker at its own loopback address. `BrowserSession` is
the port every leg drives, in tracker17's terms of finding, reading, typing and loading, and no
library's type appears in it. The served-page verdict reads three facts the browser reports about
its own document, and no title, string or element the tracker writes:

- the document's address is the address the leg opened, which rules out the browser's own error
  page, since that page has an address of its own;
- the navigation's response status is 200, or 0 where the browser reports none;
- the body holds a child node, which rules out the tracker's refusal, sent with an empty body.

The page's own loads are plain values a browser reported, `None` where it reported no status. The
in-page scripts are written once, here, as script bodies. A script that acts on an element reads it
as `arguments[0]` and a handed value as `arguments[1]`; one that takes no element reads its value
as `arguments[0]`. Each adapter runs them through its own library.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass
from urllib.parse import urlsplit

from tests.e2e.targets import Target, css

PROBE = (
    "return [document.documentURI, "
    "(performance.getEntriesByType('navigation')[0] || {}).responseStatus || 0, "
    "document.body !== null && document.body.childNodes.length > 0];"
)
OPENED_STATUSES = (200, 0)
READING_LENGTH = 5
MARK_PROPERTY = "__endToEndDocumentMark"
START_PRESS_PROPERTY = "__endToEndStartPress"
START_BUTTON_ID = "start-press"
START_BUTTON = css(f"#{START_BUTTON_ID}")

_NAMED_RESOURCES = """
const named = [];
for (const element of document.querySelectorAll('link[href], script[src], img[src]')) {
  named.push(element.href || element.src);
}
"""
NAMED_RESOURCES_SCRIPT = _NAMED_RESOURCES + "return named;"
LOADS_PROBE = (
    "const entries = (type) => performance.getEntriesByType(type).map((entry) => "
    "[entry.name, typeof entry.responseStatus === 'number' ? entry.responseStatus : null]);"
    + _NAMED_RESOURCES
    + "return [entries('navigation'), entries('resource'), named];"
)

DESCRIPTION_SCRIPT = """
const element = arguments[0];
const flatten = (text) => text.replace(/\\s+/g, ' ').trim();
const isHidden = (node) => {
  const style = getComputedStyle(node);
  return style.display === 'none' || style.visibility === 'hidden'
    || style.visibility === 'collapse' || node.getAttribute('aria-hidden') === 'true';
};
const alternative = (node, includeHidden) => {
  if (node.nodeType === Node.TEXT_NODE) return node.textContent;
  if (node.nodeType !== Node.ELEMENT_NODE) return '';
  const hidden = isHidden(node);
  if (hidden && !includeHidden) return '';
  const label = node.getAttribute('aria-label');
  if (label && label.trim()) return label;
  if (node.tagName === 'IMG' && node.alt) return node.alt;
  let text = '';
  for (const child of node.childNodes) text += alternative(child, includeHidden && hidden);
  return getComputedStyle(node).display === 'inline' ? text : ' ' + text + ' ';
};
const ids = (element.getAttribute('aria-describedby') || '').split(/\\s+/).filter(Boolean);
const referenced = ids.map((id) => document.getElementById(id)).filter(Boolean);
if (referenced.length > 0) {
  return flatten(referenced.map((node) => alternative(node, true)).join(' '));
}
const description = element.getAttribute('aria-description');
if (description && description.trim()) return flatten(description);
const title = element.getAttribute('title');
const named = element.hasAttribute('aria-labelledby')
  || (element.getAttribute('aria-label') || '').trim() !== ''
  || (element.labels && element.labels.length > 0)
  || (['BUTTON', 'A', 'SUMMARY'].includes(element.tagName) && element.textContent.trim() !== '');
return title && title.trim() && named ? flatten(title) : '';
"""
VISIBLE_SCRIPT = """
const box = arguments[0].getBoundingClientRect();
return box.width > 0 && box.height > 0 && getComputedStyle(arguments[0]).visibility !== 'hidden';
"""
FILL_SCRIPT = """
const element = arguments[0];
element.focus();
let prototype = Object.getPrototypeOf(element);
let descriptor = null;
while (prototype !== null && !(descriptor && descriptor.set)) {
  descriptor = Object.getOwnPropertyDescriptor(prototype, 'value');
  prototype = Object.getPrototypeOf(prototype);
}
descriptor.set.call(element, arguments[1]);
element.setCustomValidity('');
element.dispatchEvent(new Event('input', {bubbles: true}));
element.dispatchEvent(new Event('change', {bubbles: true}));
"""
IS_FOCUSED_SCRIPT = "return document.activeElement === arguments[0];"
FOCUSED_PROPERTY_SCRIPT = """
const active = document.activeElement;
return active === null ? null : active[arguments[0]];
"""
COMPUTED_STYLE_SCRIPT = "return getComputedStyle(arguments[0]).getPropertyValue(arguments[1]);"
PROPERTY_SCRIPT = "return arguments[0][arguments[1]];"
_READING_VALUES = (
    "[document.documentURI, performance.timeOrigin, document.readyState === 'complete', "
    "((performance.getEntriesByType('navigation')[0] || {}).loadEventEnd || 0) > 0, "
    f"window.{MARK_PROPERTY} === arguments[0]]"
)
MARK_SCRIPT = f"window.{MARK_PROPERTY} = arguments[0]; return {_READING_VALUES};"
READING_SCRIPT = f"return {_READING_VALUES};"
BARE_PAGE_SCRIPT = (
    "const button = document.createElement('button');"
    "button.type = 'button';"
    f"button.id = '{START_BUTTON_ID}';"
    "button.style.cssText = 'display: block; width: 120px; height: 48px; margin: 16px;';"
    f"window.{START_PRESS_PROPERTY} = false;"
    "if (!document.body) document.documentElement.appendChild(document.createElement('body'));"
    "document.body.replaceChildren(button);"
    "button.addEventListener('click', (event) => {"
    f" if (event.isTrusted && event.target === button) window.{START_PRESS_PROPERTY} = true;"
    "});"
)
START_PRESS_SCRIPT = f"return window.{START_PRESS_PROPERTY} === true;"


@dataclass(frozen=True)
class PageReport:
    """What a browser says about the document it holds."""

    document_address: str
    status: int
    has_content: bool

    @classmethod
    def from_probe(cls, values: Sequence[object]) -> PageReport:
        """Read the three values `PROBE` returns, in the order it returns them."""
        address, status, has_content = values
        return cls(str(address), int(str(status)), bool(has_content))


@dataclass(frozen=True)
class DocumentReading:
    """What a browser says about the document it holds, to tell the answer page from the others.

    Plain values only, so no library type enters the port. `time_origin` is the document's own
    `performance.timeOrigin`, the same value for the same document and another for any other.
    """

    address: str
    time_origin: float
    complete: bool
    load_ended: bool
    holds_mark: bool

    @classmethod
    def from_probe(cls, values: object) -> DocumentReading | None:
        """Read the five values `MARK_SCRIPT` and `READING_SCRIPT` return, in that order.

        `None` for an answer that is not five values, or whose time origin is not a number: an
        answer that is not a reading is "not yet".
        """
        if not isinstance(values, list | tuple) or len(values) != READING_LENGTH:
            return None
        address, time_origin, complete, load_ended, holds_mark = values
        if isinstance(time_origin, bool) or not isinstance(time_origin, int | float):
            return None
        return cls(
            str(address), float(time_origin), bool(complete), bool(load_ended), bool(holds_mark)
        )

    def replaces(self, marked: DocumentReading) -> bool:
        """True when this is the answer page for the marked document.

        It is another document (another time origin), at the marked document's origin, finished
        loading and without the mark.
        """
        return (
            self.time_origin != marked.time_origin
            and _origin(self.address) == _origin(marked.address)
            and self.complete
            and self.load_ended
            and not self.holds_mark
        )


def _origin(address: str) -> tuple[str, str]:
    """The scheme and network location: `about:blank` and an error page have their own."""
    parts = urlsplit(address)
    return (parts.scheme, parts.netloc)


class BrowserSession:
    """The port a leg drives: one started browser, whichever library started it.

    Both adapters keep this contract, and no library's type appears in it. `open` opens the
    address, `report` says what the browser holds now, and `release` gives the browser's release
    as the leg prints it. `close` is best-effort: a browser that is already gone is not an error.

    The steps take a `Target`. The multi-element reads give one entry per match, in document
    order. Every other step that takes a target raises `NotOnPage` unless exactly one element
    matches. `open` and `reload` raise `WaitedPastBound` when the page has not loaded within the
    bound.
    """

    def open(self, address: str) -> None:
        """Open the address in the browser."""
        raise NotImplementedError

    def report(self) -> PageReport:
        """What the browser says about the document it holds now."""
        raise NotImplementedError

    def release(self) -> str:
        """The browser release, as the leg records it."""
        raise NotImplementedError

    def close(self) -> None:
        """End the session. Best-effort: a browser that is already gone is not an error."""
        raise NotImplementedError

    def reload(self) -> None:
        """Load the document again."""
        raise NotImplementedError

    def address(self) -> str:
        """The document's address."""
        raise NotImplementedError

    def title(self) -> str:
        """The document's title."""
        raise NotImplementedError

    def content(self) -> str:
        """The document's markup as the browser serialises it."""
        raise NotImplementedError

    def count(self, target: Target) -> int:
        """How many elements match the target."""
        raise NotImplementedError

    def texts(self, target: Target) -> list[str]:
        """Each match's text content, character for character."""
        raise NotImplementedError

    def rendered_texts(self, target: Target) -> list[str]:
        """Each match's rendered text."""
        raise NotImplementedError

    def dom_properties(self, target: Target, name: str) -> list[object]:
        """Each match's property of that name."""
        raise NotImplementedError

    def value(self, target: Target) -> str:
        """The value of the one field that matches."""
        raise NotImplementedError

    def dom_attribute(self, target: Target, name: str) -> str | None:
        """The one match's attribute, as the markup wrote it; None when it has none."""
        raise NotImplementedError

    def computed_style(self, target: Target, name: str) -> str:
        """The one match's computed style of that name."""
        raise NotImplementedError

    def visible(self, target: Target) -> bool:
        """True when the one match has a box and is not hidden."""
        raise NotImplementedError

    def focused(self, target: Target) -> bool:
        """True when the one match is the document's focused element."""
        raise NotImplementedError

    def description(self, target: Target) -> str:
        """The one match's accessible description."""
        raise NotImplementedError

    def focused_property(self, name: str) -> object:
        """The focused element's property of that name; None when nothing has focus."""
        raise NotImplementedError

    def loads(self) -> PageLoads:
        """The loads of the current document, as the browser reported them."""
        raise NotImplementedError

    def fill(self, target: Target, value: str) -> None:
        """Make the one field hold exactly the value, the empty value included."""
        raise NotImplementedError

    def type_keys(self, target: Target, text: str) -> None:
        """Press each character of the text as a key, in the one field."""
        raise NotImplementedError

    def press(self, target: Target, key: str) -> None:
        """Press `"Enter"` or one character as a key, on the one match."""
        raise NotImplementedError

    def click(self, target: Target) -> None:
        """Press the one match with the pointer."""
        raise NotImplementedError

    def mark_document(self, mark: int) -> None:
        """Mark the document the page holds now, and keep its reading with that mark.

        A library error propagates.
        """
        raise NotImplementedError

    def document_replaced(self, mark: int) -> bool:
        """True only once the browser holds a document that replaces the one marked with the mark.

        That document is another one, by its time origin, at the marked document's origin, finished
        loading and without the mark (`DocumentReading.replaces`). False, never an error, in five
        cases: while the marked document is there in any state, torn down included; for a document
        at another origin; for a document still loading; while the library reports an error; and
        for a mark the session was not last handed.
        """
        raise NotImplementedError

    def hold_bare_page(self) -> None:
        """Make the document held now into the bare page: one button, no word, no address.

        The button is the start press's target. Nothing is opened or fetched, and any earlier
        record of a press is cleared.
        """
        raise NotImplementedError

    def start_press_reached(self) -> bool:
        """True once the bare page's button itself has received a trusted pointer press.

        False before that, and on any page that is not the bare page.
        """
        raise NotImplementedError


@dataclass(frozen=True)
class PageLoads:
    """The loads of one document: its own status, each other load's status, and the failed ones.

    A status is what the browser reported, and `None` where it reported none: never 0, and never a
    pass. A load is failed when the browser reported it failed and gave no answer, or when the
    document names it and no load of it was reported.
    """

    document_status: int | None
    answers: dict[str, int | None]
    failed: list[str]

    @classmethod
    def from_reports(
        cls,
        *,
        document_status: int | None,
        answers: dict[str, int | None],
        reported_failed: Sequence[str],
        named: Sequence[str],
    ) -> PageLoads:
        """Build the loads from what a browser reported, with each failure listed once.

        Reported failures with no answer come first, in the order reported, then each named
        resource that has neither an answer nor a failure reported.
        """
        failed: list[str] = []
        for address in [*reported_failed, *named]:
            if address not in answers and address not in failed:
                failed.append(address)
        return cls(document_status, dict(answers), failed)

    @classmethod
    def from_probe(cls, values: Sequence[object]) -> PageLoads:
        """Read the three lists `LOADS_PROBE` returns, in the order it returns them.

        They are the navigation entries, the resource entries (each an address and a status) and
        the addresses the document names. A timing entry with status 0 is a reported failure.
        """
        navigation, resources, named = values
        document_status: int | None = None
        answers: dict[str, int | None] = {}
        reported_failed: list[str] = []
        for address, status in _entries(navigation)[:1]:
            document_status = status or None
            if status == 0:
                reported_failed.append(address)
        for address, status in _entries(resources):
            if status == 0:
                reported_failed.append(address)
            else:
                answers[address] = status
        return cls.from_reports(
            document_status=document_status,
            answers=answers,
            reported_failed=reported_failed,
            named=[str(address) for address in _list_of(named)],
        )


def _list_of(values: object) -> list[object]:
    return list(values) if isinstance(values, list | tuple) else []


def _entries(values: object) -> list[tuple[str, int | None]]:
    """Each timing entry a probe returned as an address and a status, `None` for none."""
    pairs = [_list_of(entry) for entry in _list_of(values)]
    return [(str(pair[0]), None if pair[1] is None else int(str(pair[1]))) for pair in pairs]


class ReportedLoads:
    """The loads of the current document, fed from a library's events as plain values."""

    def __init__(self) -> None:
        self._document_status: int | None = None
        self._answers: dict[str, int | None] = {}
        self._failed: list[str] = []

    def navigation_started(self) -> None:
        """A new document is being loaded: forget every load of the earlier one."""
        self._document_status = None
        self._answers = {}
        self._failed = []

    def answered(self, address: str, status: int, *, is_document: bool) -> None:
        """A load was answered with a status; the document's own answer is marked as such."""
        if is_document:
            self._document_status = status
        else:
            self._answers[address] = status

    def failed(self, address: str) -> None:
        """A load was reported failed."""
        self._failed.append(address)

    def loads(self, named: Sequence[str]) -> PageLoads:
        """The loads of the current document, with the addresses the document names."""
        return PageLoads.from_reports(
            document_status=self._document_status,
            answers=self._answers,
            reported_failed=self._failed,
            named=named,
        )


def page_opened(report: PageReport, address: str) -> bool:
    """True exactly when the report is of the address opened, a success, and a body with content."""
    return (
        report.document_address == address
        and report.status in OPENED_STATUSES
        and report.has_content
    )
