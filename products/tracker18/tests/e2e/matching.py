"""The text comparisons of the carried end-to-end checks: plain text, no browser.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, so the comparison a step makes is written once, here, and decides the step the same way in
every leg. It is the comparison the checks applied before the harness had a port: both sides lose
their zero-width spaces, are trimmed, and have each run of whitespace turned into one space. A
name is matched more loosely, as a person finds a button by what it says: contained, in any
letter case.
"""

from __future__ import annotations

import re

ZERO_WIDTH_SPACE = "\u200b"
WHITESPACE_RUN = re.compile(r"\s+")


def normalized(text: str) -> str:
    """The text without zero-width spaces, trimmed, each run of whitespace one space."""
    return WHITESPACE_RUN.sub(" ", text.replace(ZERO_WIDTH_SPACE, "").strip())


def has_text(actual: str, expected: str) -> bool:
    """True when the two texts are equal once both are normalised. Case counts."""
    return normalized(actual) == normalized(expected)


def contains_text(actual: str, expected: str) -> bool:
    """True when the actual text contains the expected one, once both are normalised."""
    return normalized(expected) in normalized(actual)


def name_matches(name: str, wanted: str) -> bool:
    """True when the name contains the wanted one, once both are normalised, in any letter case."""
    return normalized(wanted).lower() in normalized(name).lower()
