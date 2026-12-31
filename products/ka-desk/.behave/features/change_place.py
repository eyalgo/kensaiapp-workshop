"""How the scenarios read the change in flight where it stands: inside *Where the project stands*,
after the open station's lines and before the seed (the change request of
`2026-12-31_drop-running-now-from-the-project-screen`, items 1 to 8).

The project screen has four parts, and no part of its own for what is running. The change's lines
begin with the line that says whether a change is in flight, in the words the request fixes for
each answer of `read_change_step`, and end before the first line of the seed or of the finish line.
The lines that say this reading stopped being given or is given again, and the line that says
something shown here before is no longer given, are among them, as are the lines a screen reader
is given for each step and its run.

A line is an item of a list in the part, read as `features/change_marks.py` reads it: its own
words, without the lines nested under it and without its controls. A line is *drawn* when some of
its own words take space on the screen. A line only a screen reader is given takes no space: each
of its words sits inside an element at most 1 CSS pixel wide and high, or clipped to nothing. A line
is *heard* when no element around it is hidden from assistive technology.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`), and names no module and no function of ka-desk's code.
"""

from __future__ import annotations

import re

from change_marks import AGE, OWN_TEXT_JS, PART_OF_JS, carries_mark
from playwright.sync_api import Page

STANDS = "Where the project stands"
PROJECT_PARTS = (
    "What waits on you",
    "Where the project stands",
    "Seeds not yet picked",
    "Walked so far",
)

# The words each answer of read_change_step begins the change's place with (request, item 2).
HEADS = (
    "Change in flight: ",
    "A change is in flight, but its name can't be shown.",
    "No change is in flight.",
    "The change's state can't be shown from this file:",
    "Reading the journey",
    "Whether a change is in flight",
)
# The first words of what follows the change's lines in the part: the seed, the finish line, and
# what the journey reading says of itself.
ENDS = (
    "Picked seed: ",
    "No seed is picked.",
    "A seed is picked, but its name can't be shown.",
    "The finish line can't be shown yet.",
    "Which stations are open and which seed is picked can't be shown yet.",
    "No longer given by KensaiApp's journey server",
    "Station and seed details shown again",
)
STEP_LINE = "Step: "
RUN_LINE = "Identified as "
STATE_WORDS = ("done", "running")

# The drawn word that tells a step's change: each step and its state, then " · " and the age.
STEP_WORD = re.compile(rf"\b(?:done|running) · {AGE}(?![\w.])")

_LINES_JS = """(heading) => {
    const partOf = """ + PART_OF_JS + """;
    const ownText = """ + OWN_TEXT_JS + """;
    const section = partOf(heading);
    if (!section) return null;
    const takesNoSpace = (el) => {
        for (let at = el; at && at !== section; at = at.parentElement) {
            const box = at.getBoundingClientRect();
            const style = getComputedStyle(at);
            if (box.width <= 1 && box.height <= 1) return true;
            if (style.clipPath === 'inset(50%)' || style.clip === 'rect(0px, 0px, 0px, 0px)') return true;
        }
        return false;
    };
    const hiddenFromReaders = (el) => {
        for (let at = el; at; at = at.parentElement) {
            if (at.getAttribute && at.getAttribute('aria-hidden') === 'true') return true;
            if (at.inert) return true;
            const style = getComputedStyle(at);
            if (style.display === 'none' || style.visibility === 'hidden') return true;
        }
        return false;
    };
    return [...section.querySelectorAll('li')].map((item) => {
        let drawn = false;
        let words = 0;
        const walker = document.createTreeWalker(item, NodeFilter.SHOW_TEXT);
        while (walker.nextNode()) {
            const node = walker.currentNode;
            if (!node.textContent.trim()) continue;
            const el = node.parentElement;
            if (el.closest('li') !== item) continue;
            if (el.closest('ul, ol, button, [role=button]') !== item.closest('ul, ol')) continue;
            words += 1;
            if (!takesNoSpace(el)) drawn = true;
        }
        return {
            own: ownText(item),
            drawn: words > 0 && drawn,
            heard: !hiddenFromReaders(item),
            height: item.getBoundingClientRect().height,
        };
    }).filter((line) => line.own);
}"""


def part_lines(on: Page, heading: str = STANDS) -> list[dict] | None:
    """Every line of the part headed `heading`, in the order it stands in the page: its own words,
    whether it is drawn, whether a screen reader is given it, and its height. `None` when no part
    has that heading."""
    return on.evaluate(_LINES_JS, heading)


def change_lines(on: Page) -> list[dict]:
    """The change's lines in *Where the project stands*: from the line that says whether a change
    is in flight up to the first line of what follows it. Empty when the part draws no such line."""
    lines = part_lines(on) or []
    start = next((index for index, line in enumerate(lines) if line["own"].startswith(HEADS)), None)
    if start is None:
        return []
    found = [lines[start]]
    for line in lines[start + 1:]:
        if line["own"].startswith(ENDS):
            break
        found.append(line)
    return found


def drawn_change_lines(on: Page) -> list[str]:
    return [line["own"] for line in change_lines(on) if line["drawn"]]


def heard_change_lines(on: Page) -> list[str]:
    return [line["own"] for line in change_lines(on) if line["heard"]]


def unheard_lines(on: Page) -> list[str]:
    """The own words of each of the change's lines that only a screen reader would be given and
    that is hidden from it as well."""
    return [line["own"] for line in change_lines(on) if not line["drawn"] and not line["heard"]]


def removal_lines(lines: list[str], age: str | None = None) -> list[str]:
    """The change's lines that carry a mark and say neither which change is in flight nor which
    step: the line that says something shown here before is no longer given."""
    return [
        line for line in lines
        if carries_mark(line, age) and STEP_WORD.search(line) is None
        and not line.startswith(HEADS) and not line.startswith((STEP_LINE, RUN_LINE))
    ]


_PARTS_JS = """() => {
    const found = [];
    for (const section of document.querySelectorAll('section')) {
        if (section.closest('header, [role=banner]')) continue;
        const heading = [...section.children].find(
            (child) => /^H[1-6]$/.test(child.tagName) || child.getAttribute('role') === 'heading');
        if (heading) found.push(heading.textContent.trim());
    }
    return found;
}"""


def part_names(on: Page) -> list[str]:
    """The heading of every part on the page, in the order they stand in it."""
    return on.evaluate(_PARTS_JS)
