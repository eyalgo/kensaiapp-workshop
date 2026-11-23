"""The served-page verdict: did the page the leg opened open, judged without any Selenium.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, and QC-86 has a browser open the tracker at its own loopback address. The verdict reads
three facts the browser reports about its own document, and no title, string or element the
tracker writes:

- the document's address is the address the leg opened, which rules out the browser's own error
  page, since that page has an address of its own;
- the navigation's response status is 200, or 0 where the browser reports none;
- the body holds a child node, which rules out the tracker's refusal, sent with an empty body.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass

PROBE = (
    "return [document.documentURI, "
    "(performance.getEntriesByType('navigation')[0] || {}).responseStatus || 0, "
    "document.body !== null && document.body.childNodes.length > 0];"
)
OPENED_STATUSES = (200, 0)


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


class BrowserSession:
    """The port a leg drives: one started browser, whichever library started it.

    Both adapters keep this contract, and no library's type appears in it. `open` opens the
    address, `report` says what the browser holds now, and `release` gives the browser's release
    as the leg prints it. `close` is best-effort: a browser that is already gone is not an error.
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


def page_opened(report: PageReport, address: str) -> bool:
    """True exactly when the report is of the address opened, a success, and a body with content."""
    return (
        report.document_address == address
        and report.status in OPENED_STATUSES
        and report.has_content
    )
