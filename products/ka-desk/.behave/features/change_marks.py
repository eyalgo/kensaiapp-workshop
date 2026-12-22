"""How the scenarios of ka-desk's change marks read a mark on the page.

A change of state on the project view is marked inside the line that changed, beside its words: a
word saying the line is new or changed, then " · ", then how long ago, such as "New · just now"
(the change's spec, CP-503 and CP-507). The header's mark is the same shape, beside its state words
(CP-505), and a line saying that something left a part ends the same way (CP-504). The word is the
content seat's, so a step never names it. It looks only for the shape the spec pins: a word, the
middle dot with a space on each side, and an age in the product's own words, "just now", "{n} min
ago", "{n} hr ago", "1 day ago" or "{n} days ago", with no period after it (CP-510).

A line is an item of a list in a part of the project view. Its own words are the words the item
shows without the lines nested under it and without its controls, so that a mark on a nested line is
never read as its parent's. Everything here is read from the page as the browser draws it, through
the browser way in (`features/ka_desk.py`), and names no module and no function of ka-desk's code.
"""

from __future__ import annotations

import re

from playwright.sync_api import Page

AGE = r"(?:just now|\d+ min ago|\d+ hr ago|1 day ago|\d+ days ago)"
MARK = re.compile(rf"[^\W\d_]+ · {AGE}(?![\w.])")
JUST_NOW = "just now"


def mark_with_age(age: str) -> re.Pattern[str]:
    return re.compile(rf"[^\W\d_]+ · {re.escape(age)}(?![\w.])")


def carries_mark(text: str, age: str | None = None) -> bool:
    found = MARK if age is None else mark_with_age(age)
    return found.search(text) is not None


# Each piece of text an element holds, joined with a space, so two pieces drawn side by side stay
# two words; the whitespace is then folded.
TEXT_OF_JS = """(element) => {
    const pieces = [];
    const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) pieces.push(walker.currentNode.textContent);
    return pieces.join(' ').replace(/\\s+/g, ' ').trim();
}"""

PART_OF_JS = """(heading) => {
    for (const h of document.querySelectorAll('h1, h2, h3, h4, [role=heading]')) {
        if (h.textContent.trim() === heading) return h.closest('section');
    }
    return null;
}"""

OWN_TEXT_JS = """(item) => {
    const textOf = """ + TEXT_OF_JS + """;
    const copy = item.cloneNode(true);
    for (const nested of copy.querySelectorAll('ul, ol, button, [role=button]')) nested.remove();
    return textOf(copy);
}"""

_LINES_JS = """(heading) => {
    const partOf = """ + PART_OF_JS + """;
    const ownText = """ + OWN_TEXT_JS + """;
    const section = partOf(heading);
    if (!section) return [];
    return [...section.querySelectorAll('li')].map(ownText).filter(Boolean);
}"""


def line_texts(on: Page, heading: str) -> list[str]:
    """The own words of every line of the part headed `heading`, in the order they are drawn."""
    return on.evaluate(_LINES_JS, heading)


def lines_holding(on: Page, heading: str, text: str) -> list[str]:
    return [line for line in line_texts(on, heading) if text in line]


def banner_text(on: Page) -> str:
    return on.evaluate(
        "() => { const textOf = " + TEXT_OF_JS + ";"
        " const header = document.querySelector('header, [role=banner]');"
        " return header ? textOf(header) : ''; }"
    )


# Each element of a live region whose words hold `text`.
_ANNOUNCED_JS = """(text) => {
    const live = '[aria-live]:not([aria-live="off"]), [role=alert], [role=status], [role=log]';
    return [...document.querySelectorAll(live)]
        .map((region) => region.textContent)
        .filter((words) => words.toLowerCase().includes(text));
}"""


def announced_holding(on: Page, text: str) -> list[str]:
    return on.evaluate(_ANNOUNCED_JS, text.lower())


# In every frame the browser draws, the line of the part headed `heading` whose own words hold
# `line`: where its words stand, and where its mark stands, how opaque the mark is and what it
# reads. The mark is the element around the text that holds the age, inside the line and outside
# the lines nested under it. It runs until `seconds` have passed or the recording is stopped.
_WATCH_JS = """(argument) => {
    const partOf = """ + PART_OF_JS + """;
    const ownText = """ + OWN_TEXT_JS + """;
    const age = new RegExp(argument.age);
    const opacityOf = (el) => {
        let value = 1;
        for (let at = el; at; at = at.parentElement) value *= parseFloat(getComputedStyle(at).opacity);
        return value;
    };
    window.__kaDeskMarkFrames = [];
    window.__kaDeskMarkStop = false;
    const until = performance.now() + argument.seconds * 1000;
    const frame = () => {
        let seen = null;
        const section = partOf(argument.heading);
        const item = section && [...section.querySelectorAll('li')]
            .find((li) => ownText(li).includes(argument.line));
        if (item) {
            seen = {own: ownText(item), words: null, mark: null};
            const walker = document.createTreeWalker(item, NodeFilter.SHOW_TEXT);
            while (walker.nextNode()) {
                const node = walker.currentNode;
                if (node.parentElement.closest('li') !== item) continue;
                const el = node.parentElement;
                if (seen.words === null && node.textContent.includes(argument.line)) {
                    seen.words = {top: el.getBoundingClientRect().top};
                }
                if (seen.mark === null && age.test(node.textContent)) {
                    seen.mark = {top: el.getBoundingClientRect().top, opacity: opacityOf(el),
                                 text: el.textContent};
                }
            }
        }
        window.__kaDeskMarkFrames.push({t: performance.now(), line: seen});
        if (!window.__kaDeskMarkStop && performance.now() < until) requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
    return true;
}"""


def start_watching(on: Page, heading: str, line: str, seconds: float) -> None:
    on.evaluate(_WATCH_JS, {"heading": heading, "line": line, "seconds": seconds, "age": AGE})


def stop_watching(on: Page) -> None:
    on.evaluate("() => { window.__kaDeskMarkStop = true; }")


def watched_frames(on: Page) -> list[dict]:
    return on.evaluate("() => window.__kaDeskMarkFrames || []")
