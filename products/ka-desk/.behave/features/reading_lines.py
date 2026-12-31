"""How the scenarios of the lines that say the change reading stopped being given, or is given
again, find a line whose words they cannot name (the change's spec, CP-575 to CP-579; the change
request of `2026-12-31_drop-running-now-from-the-project-screen`, item 2).

The words of those lines are the change's text, written by the content seat. A step finds such a
line by where the change's lines in *Where the project stands* draw it, notes its words without the
` · ` and the age it ends with, and finds it again by those words. A line watched in every frame is
read here too: where its words stand and how opaque they are, in every frame the browser draws.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`), as `features/change_marks.py` reads a line, and names no module and no
function of ka-desk's code.
"""

from __future__ import annotations

import re

from behave.runner import Context
from change_marks import AGE, OWN_TEXT_JS, PART_OF_JS, carries_mark

STANDS = "Where the project stands"
AGE_AT_END = re.compile(rf"\s*·\s*{AGE}$")


def words_of(line: str) -> str:
    """A line's words without the ` · ` and the age it ends with."""
    return AGE_AT_END.sub("", line).strip()


def noted(context: Context, label: str) -> str:
    found = getattr(context, "noted_lines", {})
    assert label in found, f"No line was noted as {label!r}."
    return found[label]


def note(context: Context, label: str, line: str) -> None:
    if not hasattr(context, "noted_lines"):
        context.noted_lines = {}
    context.noted_lines[label] = words_of(line)


def is_noted_line(line: str, words: str) -> bool:
    return carries_mark(line) and words_of(line) == words


LINES_WATCH_JS = """(argument) => {
    const partOf = """ + PART_OF_JS + """;
    const ownText = """ + OWN_TEXT_JS + """;
    const opacityOf = (el) => {
        let value = 1;
        for (let at = el; at; at = at.parentElement) value *= parseFloat(getComputedStyle(at).opacity);
        return value;
    };
    window.__kaDeskLineFrames = [];
    window.__kaDeskLineStop = false;
    const until = performance.now() + argument.seconds * 1000;
    const frame = () => {
        const lines = [];
        const section = partOf(argument.heading);
        for (const item of section ? section.querySelectorAll('li') : []) {
            const own = ownText(item);
            if (!own) continue;
            let top = null, opacity = 1;
            const walker = document.createTreeWalker(item, NodeFilter.SHOW_TEXT);
            while (walker.nextNode()) {
                const node = walker.currentNode;
                if (!node.textContent.trim() || node.parentElement.closest('li') !== item) continue;
                if (node.parentElement.closest('ul, ol, button, [role=button]') !== item.closest('ul, ol')) continue;
                const range = document.createRange();
                range.selectNodeContents(node);
                const box = range.getBoundingClientRect();
                if (top === null) top = box.top;
                opacity = Math.min(opacity, opacityOf(node.parentElement));
            }
            lines.push({own, top, opacity});
        }
        window.__kaDeskLineFrames.push({t: performance.now(), lines});
        if (!window.__kaDeskLineStop && performance.now() < until) requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
    return true;
}"""
