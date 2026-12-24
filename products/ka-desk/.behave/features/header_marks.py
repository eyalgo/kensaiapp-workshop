"""How the scenarios read the mark that stands beside the header's state words, and watch it frame
by frame.

The header carries at most one mark, beside its state words: its words, then " · ", then how long
ago (the change's spec, CP-505, CP-593 and CP-594). The words of the marks that say the walks
reading is no longer given, or is given again, are the content seat's, so no step names them. A
step finds the header's mark by its shape alone, as `features/change_marks.py` reads a mark: the
smallest element of the page's banner whose words end with a word, " · " and an age. It notes the
mark's words without the " · " and the age, as `features/reading_lines.py` notes a line, and finds
it again by those words.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`), and names no module and no function of ka-desk's code.
"""

from __future__ import annotations

from change_marks import AGE, TEXT_OF_JS
from playwright.sync_api import Page

# The banner's marks: each element whose words hold a mark, leaving out every element that holds
# a smaller element whose words hold it too, so that only the mark's own element is read.
_FIND_MARKS_JS = """
    const textOf = """ + TEXT_OF_JS + """;
    const shape = new RegExp('\\\\p{L}+ · ' + argument.age + '(?![\\\\p{L}\\\\p{N}_.])', 'u');
    const header = document.querySelector('header, [role=banner]');
    const holds = (el) => shape.test(textOf(el));
    const marks = header
        ? [...header.querySelectorAll('*')].filter(
            (el) => holds(el) && ![...el.children].some(holds))
        : [];
"""

_MARKS_JS = "(argument) => {" + _FIND_MARKS_JS + " return marks.map(textOf); }"


def header_marks(on: Page) -> list[str]:
    """The words of every mark the header carries, each with its age, in the order drawn."""
    return on.evaluate(_MARKS_JS, {"age": AGE})


# In every frame the browser draws: where the header's state words stand, and where its one mark
# stands, how opaque it is and what it reads. It runs until `seconds` have passed or it is stopped.
_WATCH_JS = """(argument) => {
    const opacityOf = (el) => {
        let value = 1;
        for (let at = el; at; at = at.parentElement) value *= parseFloat(getComputedStyle(at).opacity);
        return value;
    };
    window.__kaDeskHeaderFrames = [];
    window.__kaDeskHeaderStop = false;
    const until = performance.now() + argument.seconds * 1000;
    const frame = () => {
        """ + _FIND_MARKS_JS + """
        const states = header
            ? [...header.querySelectorAll('*')].filter((el) => textOf(el) === argument.state)
            : [];
        const seen = {t: performance.now(), state: null, marks: marks.length, mark: null};
        if (states.length) seen.state = {top: states[states.length - 1].getBoundingClientRect().top};
        if (marks.length) {
            const el = marks[0];
            seen.mark = {top: el.getBoundingClientRect().top, opacity: opacityOf(el), text: textOf(el)};
        }
        window.__kaDeskHeaderFrames.push(seen);
        if (!window.__kaDeskHeaderStop && performance.now() < until) requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
    return true;
}"""


def start_watching_header(on: Page, state: str, seconds: float) -> None:
    on.evaluate(_WATCH_JS, {"age": AGE, "state": state, "seconds": seconds})


def stop_watching_header(on: Page) -> None:
    on.evaluate("() => { window.__kaDeskHeaderStop = true; }")


def watched_header_frames(on: Page) -> list[dict]:
    return on.evaluate("() => window.__kaDeskHeaderFrames || []")
