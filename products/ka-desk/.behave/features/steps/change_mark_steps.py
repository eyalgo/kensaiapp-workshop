"""The steps of the scenarios in which a change of state on the project view is marked where it
happened, with a word and how long ago.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`), and reads a mark as `features/change_marks.py` says.

The words a step looks for are only the ones the change's spec pins: the lines it quotes as the
product draws them today ("Change in flight: …", "Step: …", "Open station: …", "No station is
open.", "{station name} · open · ticked", "{n} of {m} stations ticked", "{n} stations"), the header's
two state words and the window's title, the age words of CONTENT.md, and the words the scripted
server itself gives. The word of a mark and the words of a line saying something left are the
change's text, and no step names them.
"""

from __future__ import annotations

import re
import time

from behave import then, when
from behave.runner import Context
from change_marks import (
    JUST_NOW,
    MARK,
    announced_holding,
    banner_text,
    carries_mark,
    line_texts,
    lines_holding,
)
from journey_server_fixture import ScriptedServer
from ka_desk import Desk, new_desk
from motion_page import PART_HEADINGS, wait_until
from playwright.sync_api import Page

SCREEN_TIMEOUT_MS = 60_000
NEW_THING_TIMEOUT_MS = 10_000
AGE_TIMEOUT_MS = 100_000
TWO_SECONDS_MS = 2_000
POLL_SECONDS = 0.1
FINISH_LINE = re.compile(r"\bfinish line\b", re.IGNORECASE)
CLAIMS = re.compile(r"\b(?:open|pick)\w*", re.IGNORECASE)


def desk(context: Context) -> Desk:
    if not hasattr(context, "desk"):
        context.desk = new_desk()
        context.add_cleanup(context.desk.clean_up)
    return context.desk


def page(context: Context) -> Page:
    current = desk(context).page
    assert current is not None, "ka-desk is not open."
    return current


def server(context: Context) -> ScriptedServer:
    scripted = getattr(context, "scripted_server", None)
    assert scripted is not None, "No instance's core holds a scripted journey server."
    return scripted


def note_the_screen(context: Context) -> None:
    """Note, before the answer changes, that the page has not been reloaded and how far it is
    scrolled, so that the steps after the change can tell."""
    on = page(context)
    on.evaluate("() => { window.__kaDeskScenarioMark = 'not reloaded'; }")
    context.scroll_before = on.evaluate(
        "() => [window.scrollX, window.scrollY, "
        "(document.scrollingElement || document.documentElement).scrollTop]"
    )
    context.changed_at = time.monotonic()


def marked_lines_everywhere(on: Page) -> list[str]:
    found = [f"{heading}: {line}" for heading in PART_HEADINGS for line in line_texts(on, heading)
             if carries_mark(line)]
    header = banner_text(on)
    if carries_mark(header):
        found.append(f"the header: {header}")
    return found


# ---------------------------------------------------------------------------------------------
# When — what changes on the scripted server


@when('the scripted journey server now reads the change "{change}" as running for "{project}", waiting on')
def server_now_reads_change(context: Context, change: str, project: str) -> None:
    assert context.table is not None
    steps = [{"step": row["step"], "run": row["run"]} for row in context.table]
    note_the_screen(context)
    server(context).set_change(project, status="running", change=change, steps=steps)


@when('the scripted journey server now reads no walk as running for "{project}"')
def server_now_reads_no_walk(context: Context, project: str) -> None:
    note_the_screen(context)
    server(context).set_walks_running(project, {})


@when('the seed\'s station "{station}" is ticked on the scripted journey server for "{project}"')
def seed_station_ticked(context: Context, station: str, project: str) -> None:
    scripted = server(context)
    stations = scripted.journey(project)["stations"]
    assert any(entry["name"] == station for entry in stations), f"The seed lists no {station!r}."
    for entry in stations:
        if entry["name"] == station:
            entry["ticked"] = True
    note_the_screen(context)
    scripted.save()


@when('the open station "{station}" leaves the scripted journey server\'s answer for "{project}"')
def open_station_leaves(context: Context, station: str, project: str) -> None:
    scripted = server(context)
    journey = scripted.journey(project)
    before = len(journey["open_stations"])
    journey["open_stations"] = [entry for entry in journey["open_stations"] if entry["name"] != station]
    assert len(journey["open_stations"]) < before, f"{station!r} was not an open station."
    note_the_screen(context)
    scripted.save()


# ---------------------------------------------------------------------------------------------
# Then — a mark on a line


def _wait_for_marked_line(context: Context, heading: str, text: str, age: str, timeout_ms: int) -> None:
    on = page(context)
    wait_until(
        lambda: any(carries_mark(line, age) for line in lines_holding(on, heading, text)),
        timeout_ms,
        lambda: (
            f'No line of {heading!r} that shows {text!r} carries a mark ending "· {age}": '
            f"{line_texts(on, heading)!r}"
        ),
    )


@then('the line "{text}" in "{heading}" carries a mark ending "· {age}"')
def line_carries_mark(context: Context, text: str, heading: str, age: str) -> None:
    timeout = AGE_TIMEOUT_MS if age != JUST_NOW else NEW_THING_TIMEOUT_MS
    _wait_for_marked_line(context, heading, text, age, timeout)


@then('the line "{text}" in "{heading}" still carries its mark ending "· {age}" now')
def line_keeps_mark_now(context: Context, text: str, heading: str, age: str) -> None:
    # Waiting for the age could let a reset mark grow back to the expected age and pass.
    lines = lines_holding(page(context), heading, text)
    assert len(lines) == 1 and carries_mark(lines[0], age), (
        f"The surviving line {text!r} in {heading!r} did not keep its mark aged {age!r}: {lines!r}"
    )


@then('within 2 seconds, the line "{text}" in "{heading}" shows, carrying a mark ending "· just now"')
def line_carries_mark_within_two_seconds(context: Context, text: str, heading: str) -> None:
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    _wait_for_marked_line(context, heading, text, JUST_NOW, left)


@then('the line "{text}" in "{heading}" carries no mark')
def line_carries_no_mark(context: Context, text: str, heading: str) -> None:
    on = page(context)
    wait_until(
        lambda: bool(lines_holding(on, heading, text)),
        SCREEN_TIMEOUT_MS,
        lambda: f"{heading!r} shows no line holding {text!r}: {line_texts(on, heading)!r}",
    )
    marked = [line for line in lines_holding(on, heading, text) if carries_mark(line)]
    assert not marked, f"A line of {heading!r} that shows {text!r} carries a mark: {marked!r}"


@then("for {seconds:g} seconds, nothing in the header and no line of the project view carries a mark")
def no_mark_for(context: Context, seconds: float) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        marked = marked_lines_everywhere(on)
        assert not marked, f"These carry a mark: {marked!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then("nothing in the header and no line of the project view carries a mark")
def no_mark_now(context: Context) -> None:
    marked = marked_lines_everywhere(page(context))
    assert not marked, f"These carry a mark: {marked!r}"


@then('the line "{text}" in "{heading}" is the only thing on the project view that carries a mark')
def only_line_marked(context: Context, text: str, heading: str) -> None:
    marked = marked_lines_everywhere(page(context))
    others = [line for line in marked if not (line.startswith(f"{heading}: ") and text in line)]
    assert len(marked) == 1 and not others, f"These carry a mark: {marked!r}"


@then('no line of the project view carries a mark ending "· just now"')
def no_just_now_mark(context: Context) -> None:
    on = page(context)
    marked = [line for heading in PART_HEADINGS for line in line_texts(on, heading)
              if carries_mark(line, JUST_NOW)]
    assert not marked, f'These lines carry a mark ending "· just now": {marked!r}'


@then('nothing that reads "just now" is announced')
def nothing_announced(context: Context) -> None:
    found = announced_holding(page(context), JUST_NOW)
    assert not found, f'A live region announces words that read "just now": {found!r}'


# ---------------------------------------------------------------------------------------------
# Then — a line saying something left a part, and the line saying the journey reading is back


@then(
    '"Where the project stands" draws one more line carrying a mark ending "· just now", '
    'besides "{kept}", which does not name "{gone}" and comes before the line about the finish line'
)
def stands_says_something_left(context: Context, kept: str, gone: str) -> None:
    on = page(context)
    heading = "Where the project stands"

    def others() -> list[int]:
        lines = line_texts(on, heading)
        return [index for index, line in enumerate(lines)
                if carries_mark(line, JUST_NOW) and kept not in line]

    wait_until(
        lambda: bool(others()),
        NEW_THING_TIMEOUT_MS,
        lambda: f'No line of {heading!r} but {kept!r} carries a mark: {line_texts(on, heading)!r}',
    )
    lines = line_texts(on, heading)
    found = others()
    assert len(found) == 1, f"More than one such line is drawn: {[lines[i] for i in found]!r}"
    said = lines[found[0]]
    slug = "-".join(gone.lower().split())
    assert gone.lower() not in said.lower() and slug not in said.lower(), (
        f"The line names what left: {said!r}"
    )
    finish = [index for index, line in enumerate(lines) if FINISH_LINE.search(line)]
    assert finish, f"{heading!r} draws no line about the finish line: {lines!r}"
    assert found[0] < finish[0], f"The line does not come before the finish line's: {lines!r}"


@then(
    'the one line in "Where the project stands" that carries a mark holds the words "station" and '
    '"seed", no word that begins with "open" or "pick", and does not say anything cannot be shown'
)
def stands_back_line(context: Context) -> None:
    on = page(context)
    heading = "Where the project stands"

    def marked() -> list[str]:
        return [line for line in line_texts(on, heading) if carries_mark(line, JUST_NOW)]

    wait_until(
        lambda: len(marked()) == 1 and "No longer given" not in marked()[0],
        NEW_THING_TIMEOUT_MS,
        lambda: f"{heading!r} does not draw one line carrying a mark: {line_texts(on, heading)!r}",
    )
    said = marked()[0]
    assert re.search(r"\bstations?\b", said, re.IGNORECASE), f'No word "station": {said!r}'
    assert re.search(r"\bseeds?\b", said, re.IGNORECASE), f'No word "seed": {said!r}'
    claims = CLAIMS.findall(said)
    assert not claims, f'The line holds words that begin with "open" or "pick", {claims!r}: {said!r}'
    assert not re.search(r"\bcan(?:not|['’]t) be shown\b", said, re.IGNORECASE), said


# ---------------------------------------------------------------------------------------------
# Then — the header and the window's title


@then('the header carries a mark beside its state words "{state}", ending "· just now"')
def header_carries_mark(context: Context, state: str) -> None:
    on = page(context)
    wait_until(
        lambda: state in banner_text(on) and carries_mark(banner_text(on), JUST_NOW),
        NEW_THING_TIMEOUT_MS,
        lambda: f'The header does not carry a mark beside {state!r}: {banner_text(on)!r}',
    )


@then("the header carries no mark")
def header_carries_no_mark(context: Context) -> None:
    header = banner_text(page(context))
    assert MARK.search(header) is None, f"The header carries a mark: {header!r}"


@then('the window\'s title reads exactly "{title}"')
def title_reads_exactly(context: Context, title: str) -> None:
    on = page(context)
    wait_until(
        lambda: on.title() == title,
        NEW_THING_TIMEOUT_MS,
        lambda: f"The window's title reads {on.title()!r}, not {title!r}.",
    )
