"""The steps that read *Running now* in the scenarios in which ka-desk keeps the steps of the change in flight it has seen
running while a project is open, and shows the ones the walk has gone past as done: one blue stone
with no ball in the scene, and the word `done` on that step's line in *Running now* (the change's
spec, CP-672 to CP-696).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step reads, and the contract it relies on, are
`features/kept_step_page.py`'s. The steps that read the stones are
`features/steps/kept_stone_steps.py`'s. A step names the word `done`, which the spec fixes, and
otherwise only the names the scripted server gives.
"""

from __future__ import annotations

import time

from approved_scene import contrast, wait_until
from behave import then, when
from behave.runner import Context
from change_marks import MARK, announced_holding, line_texts
from journey_server_fixture import ScriptedServer
from kept_step_page import (
    DONE,
    PRIMARY_CSS,
    RUNNING_NOW,
    WHITE_CSS,
    lines_of,
    rgb_of,
    says,
    step_lines,
)
from motion_context import page

CHANGE_LINE = "Change in flight: "
NEW_THING_TIMEOUT_MS = 10_000
TWO_SECONDS_MS = 2_000
# How long a step that says a line does not say `done` keeps looking, so that a view still being
# drawn cannot pass it.
STEADY_SECONDS = 1.0
POLL_SECONDS = 0.1


def server(context: Context) -> ScriptedServer:
    scripted = getattr(context, "scripted_server", None)
    assert scripted is not None, "No instance's core holds a scripted journey server."
    return scripted


# ---------------------------------------------------------------------------------------------
# When


@when('the scripted journey server now reads a change with no name as running for "{project}"')
def server_now_reads_nameless_change(context: Context, project: str) -> None:
    context.changed_at = time.monotonic()
    server(context).set_change(project, status="running", change=None, steps=[])


# ---------------------------------------------------------------------------------------------
# Then — the word `done` in *Running now*


def _line_says(context: Context, text: str, timeout_ms: int) -> None:
    on = page(context)

    def holds() -> bool:
        found = lines_of(on, text)
        return bool(found) and len(found) == 1 and says(found[0])

    wait_until(
        holds,
        timeout_ms,
        lambda: f'No one line of "{RUNNING_NOW}" holding {text!r} says {DONE!r}: '
        f"{line_texts(on, RUNNING_NOW)!r}",
    )


@then('the line "{text}" in "Running now" says "done"')
def line_says_done(context: Context, text: str) -> None:
    _line_says(context, text, NEW_THING_TIMEOUT_MS)


@then('within 2 seconds, the line "{text}" in "Running now" says "done"')
def line_says_done_within_two_seconds(context: Context, text: str) -> None:
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    _line_says(context, text, left)


def _never_says(context: Context, text: str, seconds: float) -> None:
    on = page(context)
    wait_until(
        lambda: bool(lines_of(on, text)),
        NEW_THING_TIMEOUT_MS,
        lambda: f'"{RUNNING_NOW}" shows no line holding {text!r}: {line_texts(on, RUNNING_NOW)!r}',
    )
    deadline = time.monotonic() + seconds
    while True:
        found = lines_of(on, text) or []
        saying = [line["own"] for line in found if says(line)]
        assert not saying, f'A line of "{RUNNING_NOW}" holding {text!r} says {DONE!r}: {saying!r}'
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then('the line "{text}" in "Running now" does not say "done"')
def line_does_not_say_done(context: Context, text: str) -> None:
    _never_says(context, text, STEADY_SECONDS)


@then('for {seconds:g} seconds, the line "{text}" in "Running now" does not say "done"')
def line_does_not_say_done_for(context: Context, seconds: float, text: str) -> None:
    _never_says(context, text, seconds)


@then('for {seconds:g} seconds, the line "{text}" in "Running now" still says "done"')
def line_still_says_done_for(context: Context, seconds: float, text: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        found = lines_of(on, text) or []
        assert len(found) == 1 and says(found[0]), (
            f'No one line of "{RUNNING_NOW}" holding {text!r} says {DONE!r}: {line_texts(on, RUNNING_NOW)!r}'
        )
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then(
    'the word "done" on the line "{text}" in "Running now" stands on a chip of its own, blue words on '
    "a white ground with an outline, holding at least 4.5 to 1 against that ground"
)
def done_on_its_chip(context: Context, text: str) -> None:
    _line_says(context, text, NEW_THING_TIMEOUT_MS)
    found = lines_of(page(context), text)
    assert found
    word = found[0]["words"][0]
    assert word["chip"], f"The word {DONE!r} on {text!r} draws no ground of its own inside the line: {word!r}"
    assert word["outlined"] and word["rounded"], (
        f"The ground of the word {DONE!r} on {text!r} is not a rounded chip with an outline: {word!r}"
    )
    assert word["colour"] == PRIMARY_CSS and word["ground"] == WHITE_CSS, (
        f"The word {DONE!r} on {text!r} is {word['colour']} on {word['ground']}, not the done chip's "
        f"{PRIMARY_CSS} on {WHITE_CSS}."
    )
    held = contrast(rgb_of(word["colour"]), rgb_of(word["ground"]))
    assert held >= 4.5, f"The word {DONE!r} holds {held:.2f} to 1 against its ground, under 4.5 to 1."


@then('"Running now" lists the lines of these steps, in this order')
def steps_in_order(context: Context) -> None:
    """The step lines nested under the line of the change in flight, nearest stone first (CP-684,
    CP-685); a walk's own step lines, drawn under the walk's line, are not among them."""
    assert context.table is not None
    wanted = [row["step"] for row in context.table]
    on = page(context)

    def names() -> list[str]:
        changes = lines_of(on, CHANGE_LINE) or []
        return step_lines(changes[0]["nested"]) if len(changes) == 1 else []

    def matches() -> bool:
        found = names()
        return len(found) == len(wanted) and all(
            got == want or got.startswith(want + " ") for got, want in zip(found, wanted)
        )

    wait_until(
        matches,
        NEW_THING_TIMEOUT_MS,
        lambda: f'"{RUNNING_NOW}" lists the step lines {names()!r}, not the steps {wanted!r} in that order.',
    )


@then('under the line "{text}" in "Running now", the only nested line is "{nested}"')
def only_nested_line(context: Context, text: str, nested: str) -> None:
    on = page(context)

    def found() -> list[dict]:
        return lines_of(on, text) or []

    wait_until(
        lambda: len(found()) == 1 and found()[0]["nested"] == [nested],
        NEW_THING_TIMEOUT_MS,
        lambda: f'Under the line holding {text!r} in "{RUNNING_NOW}" the nested lines are '
        f"{[line['nested'] for line in found()]!r}, not only {nested!r}.",
    )


def _mark_word(context: Context, text: str) -> str:
    on = page(context)
    wait_until(
        lambda: any(MARK.search(line["own"]) for line in (lines_of(on, text) or [])),
        NEW_THING_TIMEOUT_MS,
        lambda: f'No line of "{RUNNING_NOW}" holding {text!r} carries a mark: {line_texts(on, RUNNING_NOW)!r}',
    )
    for line in lines_of(on, text) or []:
        found = MARK.search(line["own"])
        if found:
            return found.group(0).split(" · ")[0]
    raise AssertionError(f"No mark on {text!r}.")


@then('the lines "{first}" and "{second}" in "Running now" carry marks in the same words')
def marks_same_words(context: Context, first: str, second: str) -> None:
    one, other = _mark_word(context, first), _mark_word(context, second)
    assert one == other, f"The mark on {first!r} reads {one!r}, and the mark on {second!r} reads {other!r}."


@then('the lines "{first}" and "{second}" in "Running now" carry marks in different words')
def marks_different_words(context: Context, first: str, second: str) -> None:
    one, other = _mark_word(context, first), _mark_word(context, second)
    assert one != other, f"The marks on {first!r} and {second!r} both read {one!r}."


@then('"Running now" ends with an unnamed removal line marked "· just now", naming none of')
def ends_with_removal_line(context: Context) -> None:
    assert context.table is not None
    names = [row["name"] for row in context.table]
    on = page(context)

    def last() -> str:
        lines = line_texts(on, RUNNING_NOW)
        return lines[-1] if lines else ""

    def holds() -> bool:
        line = last()
        found = MARK.search(line)
        return (found is not None and found.group(0).endswith("just now") and not line.startswith("Step: ")
                and not line.startswith("Change in flight") and not any(n.casefold() in line.casefold() for n in names))

    wait_until(
        holds,
        NEW_THING_TIMEOUT_MS,
        lambda: f'"{RUNNING_NOW}" does not end with an unnamed removal line marked "· just now" naming none of '
        f"{names!r}: {line_texts(on, RUNNING_NOW)!r}",
    )


@then('nothing on the page announces "done"')
def nothing_announces_done(context: Context) -> None:
    found = announced_holding(page(context), DONE)
    assert not found, f"A live region announces words that hold {DONE!r}: {found!r}"
