"""The steps that read the one drawn word beside the change's name that tells a step's change, the
line that says something shown here before is no longer given, and the marks on the change's lines
(the change request of `2026-12-31_drop-running-now-from-the-project-screen`, items 2 and 5). The
lines are read as `features/change_place.py` says, and the shared helpers are
`features/steps/change_place_steps.py`'s.
"""

from __future__ import annotations

import re
import time

from behave import then
from behave.runner import Context
from change_marks import AGE, JUST_NOW, carries_mark
from change_place import (
    STANDS,
    STEP_WORD,
    change_lines,
    drawn_change_lines,
    removal_lines,
)
from motion_page import wait_until
from playwright.sync_api import Page
from reading_lines import is_noted_line, note, noted, words_of
from change_place_steps import (
    AGE_TIMEOUT_MS,
    NEW_THING_TIMEOUT_MS,
    POLL_SECONDS,
    _left_of_two_seconds,
    _stands,
    page,
)

# ---------------------------------------------------------------------------------------------
# Then — the drawn word that tells a step's change


def _words(on: Page) -> list[str]:
    return [line for line in drawn_change_lines(on) if STEP_WORD.search(line)]


@then("for {seconds:g} seconds, the change's drawn lines draw no word of a step's change")
def no_step_word_for(context: Context, seconds: float) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        found = _words(on)
        assert not found, f"The change's drawn lines draw a word of a step's change: {found!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then("the change's drawn lines draw no word of a step's change")
def no_step_word(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: not _words(on),
        NEW_THING_TIMEOUT_MS,
        lambda: f"The change's drawn lines draw a word of a step's change: {_words(on)!r}",
    )


def _draws_the_one_word(on: Page, word: str) -> bool:
    found = _words(on)
    if len(found) != 1 or word not in found[0]:
        return False
    return len(re.findall(rf"\b(?:done|running) · {AGE}(?![\w.])", found[0])) == 1


def _wait_for_word(context: Context, word: str, timeout_ms: int) -> None:
    on = page(context)
    wait_until(
        lambda: _draws_the_one_word(on, word),
        timeout_ms,
        lambda: (
            f"The change's drawn lines do not draw the one word {word!r}: {drawn_change_lines(on)!r}"
        ),
    )


@then('within 2 seconds, the change\'s drawn lines draw the one word "{word}"')
def step_word_within_two_seconds(context: Context, word: str) -> None:
    _wait_for_word(context, word, _left_of_two_seconds(context))


@then('the change\'s drawn lines draw the one word "{word}"')
def step_word(context: Context, word: str) -> None:
    timeout = NEW_THING_TIMEOUT_MS if word.endswith(JUST_NOW) else AGE_TIMEOUT_MS
    _wait_for_word(context, word, timeout)


@then('the change\'s drawn lines still draw the one word "{word}" now')
def step_word_now(context: Context, word: str) -> None:
    # Waiting could let a word drawn again grow back to the expected age and pass.
    on = page(context)
    assert _draws_the_one_word(on, word), (
        f"The change's drawn lines do not draw the one word {word!r} now: {drawn_change_lines(on)!r}"
    )


@then('for {seconds:g} seconds, the change\'s drawn lines still draw the one word "{word}"')
def step_word_for(context: Context, seconds: float, word: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        assert _draws_the_one_word(on, word), (
            f"The change's drawn lines do not draw the one word {word!r}: {drawn_change_lines(on)!r}"
        )
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then("the change's drawn lines still draw a word of a step's change, at any age")
def step_word_any_age(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: len(_words(on)) == 1,
        NEW_THING_TIMEOUT_MS,
        lambda: f"The change's drawn lines draw no word of a step's change: {drawn_change_lines(on)!r}",
    )


# ---------------------------------------------------------------------------------------------
# Then — the line that says something shown here before is no longer given


def _all_change_lines(on: Page) -> list[str]:
    return [line["own"] for line in change_lines(on)]


@then('the change\'s lines end with the line "{text}"')
def change_lines_end_with(context: Context, text: str) -> None:
    on = page(context)
    wait_until(
        lambda: bool(_all_change_lines(on)) and _all_change_lines(on)[-1] == text,
        NEW_THING_TIMEOUT_MS,
        lambda: f"The change's lines do not end with {text!r}: {_all_change_lines(on)!r}",
    )


def _assert_one_removal_line(context: Context, gone: str | None) -> None:
    assert context.table is not None
    names = [row["name"] for row in context.table]
    on = page(context)

    def holds() -> bool:
        lines = _all_change_lines(on)
        found = removal_lines(lines, JUST_NOW)
        if len(found) != 1 or not lines or lines[-1] != found[0]:
            return False
        if gone is not None and any(gone in line for line in lines):
            return False
        return not any(name.casefold() in found[0].casefold() for name in names)

    wait_until(
        holds,
        NEW_THING_TIMEOUT_MS,
        lambda: (
            f'The change\'s lines do not end with exactly one unnamed removal line marked "· just now" '
            f"naming none of {names!r}: {_all_change_lines(on)!r}"
        ),
    )


@then('the change\'s lines end with exactly one unnamed removal line marked "· just now", naming none of')
def one_removal_line(context: Context) -> None:
    _assert_one_removal_line(context, None)


@then(
    'the change\'s lines no longer hold "{gone}" and end with exactly one unnamed removal line marked '
    '"· just now", naming none of'
)
def one_removal_line_after_leaving(context: Context, gone: str) -> None:
    _assert_one_removal_line(context, gone)


@then(
    '"Where the project stands" draws the line "{text}" twice, once as the last of the change\'s lines '
    "and once after them"
)
def removal_line_twice(context: Context, text: str) -> None:
    on = page(context)

    def holds() -> bool:
        lines = _stands(on)
        found = [index for index, own in enumerate(lines) if own == text]
        mine = _all_change_lines(on)
        if len(found) != 2 or not mine or mine[-1] != text:
            return False
        head = next(index for index, own in enumerate(lines) if own == mine[0])
        last = head + len(mine) - 1
        return found[0] == last and found[1] > last

    wait_until(
        holds,
        NEW_THING_TIMEOUT_MS,
        lambda: f"{STANDS!r} does not draw {text!r} as the change's last line and once after it: "
        f"{_stands(on)!r}",
    )


# ---------------------------------------------------------------------------------------------
# Then — the change's lines and their marks, for the lines that say the reading stopped being given


@then(
    'right after the line "{anchor}", the change\'s lines draw a line carrying a mark ending "· {age}", '
    'noted as "{label}"'
)
def change_line_after_noted(context: Context, anchor: str, age: str, label: str) -> None:
    on = page(context)

    def found() -> str | None:
        lines = drawn_change_lines(on)
        for index, line in enumerate(lines[:-1]):
            if anchor in line and carries_mark(lines[index + 1], age):
                return lines[index + 1]
        return None

    wait_until(
        lambda: found() is not None,
        90_000,
        lambda: (
            f'The change\'s lines draw no line carrying a mark ending "· {age}" right after {anchor!r}: '
            f"{drawn_change_lines(on)!r}"
        ),
    )
    note(context, label, found())


@then('the line noted as "{label}" among the change\'s lines still shows, carrying a mark ending "· {age}"')
def noted_change_line_still_shows(context: Context, label: str, age: str) -> None:
    on = page(context)
    words = noted(context, label)
    timeout = NEW_THING_TIMEOUT_MS if age == JUST_NOW else AGE_TIMEOUT_MS
    wait_until(
        lambda: any(is_noted_line(line, words) and carries_mark(line, age) for line in drawn_change_lines(on)),
        timeout,
        lambda: f"The change's lines do not show {label!r} ending \"· {age}\": {drawn_change_lines(on)!r}",
    )


def _marked_change_lines(on: Page, leave_out: str | None) -> list[str]:
    return [
        line for line in _all_change_lines(on)
        if carries_mark(line) and not (leave_out is not None and words_of(line) == leave_out)
    ]


@then("for {seconds:g} seconds, none of the change's lines carries a mark")
def change_lines_unmarked(context: Context, seconds: float) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        assert change_lines(on), f"{STANDS!r} draws none of the change's lines: {_stands(on)!r}"
        marked = _marked_change_lines(on, None)
        assert not marked, f"These of the change's lines carry a mark: {marked!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then('for {seconds:g} seconds, none of the change\'s lines carries a mark but the line noted as "{label}"')
def change_lines_unmarked_but(context: Context, seconds: float, label: str) -> None:
    on = page(context)
    words = noted(context, label)
    deadline = time.monotonic() + seconds
    while True:
        lines = _all_change_lines(on)
        assert any(is_noted_line(line, words) for line in lines), (
            f"The change's lines no longer show {label!r}: {lines!r}"
        )
        marked = _marked_change_lines(on, words)
        assert not marked, f"These of the change's lines carry a mark: {marked!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)
