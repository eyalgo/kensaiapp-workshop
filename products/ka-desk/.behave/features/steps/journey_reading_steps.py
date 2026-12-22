"""The steps of the scenarios in which the journey server stops offering read_journey while a
project is open, offers it again, and tells two steps of the same name apart.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). A step finds a part of the project view by its heading, as
a person reading the screen does, and looks at the lines the part shows.

The words a step looks for are only the ones the change's spec pins: the parts' headings "Where the
project stands" and "Walked so far", which the spec keeps as they are; "No station is open", "No
seed is picked", "0 stations", "Nothing has been walked yet" and "ticked", which must not show;
"cannot be shown yet", the product's term for a part a reading does not give (`docs/CONTENT.md`
§ Terminology), in its "cannot" or "can't" form; "old"; "just now", the relative time below one
minute (`docs/CONTENT.md` § Grammar and mechanics); the word "run" in its four forms; and the words
the scripted server itself gives. Every other sentence is the change's text, and no step names it.
"""

from __future__ import annotations

import re
import time
from collections.abc import Callable

from behave import given, then, when
from behave.runner import Context
from journey_server_fixture import ScriptedServer, journey_answer, letters, seed_path, station_path
from ka_desk import Desk, new_desk
from playwright.sync_api import Locator, Page
from scripted_journey_server import READ_CHANGE_STEP, READ_JOURNEY, READ_WALK_STATES, READINGS

COPY_PATH = "Copy path"
COPIED = "Copied"
OLD = re.compile(r"\bold\b", re.IGNORECASE)
CANNOT_BE_SHOWN = re.compile(r"\bcan(?:not|['’]t) be shown\b", re.IGNORECASE)
COULD_NOT = re.compile(r"\bcould(?:n['’]t| not)\b|\bsorry\b", re.IGNORECASE)
JUST_NOW = "just now"
RUN_WORD = re.compile(r"\b(?:run|runs|running|ran)\b", re.IGNORECASE)

SCREEN_TIMEOUT_MS = 60_000
LOST_TIMEOUT_MS = 90_000
TWO_SECONDS_MS = 2_000
POLL_SECONDS = 0.1


# ---------------------------------------------------------------------------------------------
# Helpers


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


def wait_until(check: Callable[[], bool], timeout_ms: int, failure: Callable[[], str]) -> None:
    deadline = time.monotonic() + timeout_ms / 1000
    while True:
        if check():
            return
        if time.monotonic() >= deadline:
            raise AssertionError(failure())
        time.sleep(POLL_SECONDS)


def part(on: Page, heading: str) -> Locator:
    """The part of the project view whose heading is `heading`."""
    return (
        on.get_by_role("heading", name=heading, exact=True)
        .first.locator("xpath=ancestor::section[1]")
    )


def part_text(on: Page, heading: str) -> str:
    found = part(on, heading)
    if found.count() == 0:
        return ""
    return found.first.evaluate(_TEXT_OF_JS)


# Each piece of text an element holds, joined with a space, so that two pieces drawn side by side,
# such as a station's name and its "Old" mark, stay two words.
_TEXT_OF_JS = """(element) => {
    const pieces = [];
    const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) pieces.push(walker.currentNode.textContent);
    return pieces.join(' ').replace(/\\s+/g, ' ').trim();
}"""

# The text of each line in a part, each without the lines nested under it and without its controls.
_LINES_JS = """(section) => {
    const textOf = """ + _TEXT_OF_JS + """;
    const lines = [];
    for (const item of section.querySelectorAll('li')) {
        const copy = item.cloneNode(true);
        for (const nested of copy.querySelectorAll('ul, ol, button, [role=button]')) nested.remove();
        const text = textOf(copy);
        if (text) lines.push(text);
    }
    return lines;
}"""


def part_lines(on: Page, heading: str) -> list[str]:
    found = part(on, heading)
    if found.count() == 0:
        return []
    return found.first.evaluate(_LINES_JS)


# The words in a part that hold `mark`: from the text that holds it, the nearest element around it
# whose words say more than the mark alone, and never the whole part.
_MARKED_WORDS_JS = """([section, mark]) => {
    const textOf = """ + _TEXT_OF_JS + """;
    const found = [];
    const walker = document.createTreeWalker(section, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
        const node = walker.currentNode;
        if (!node.textContent.toLowerCase().includes(mark)) continue;
        let element = node.parentElement;
        const words = (el) => textOf(el)
            .toLowerCase().replace(mark, ' ').replace(/[^a-z]+/g, ' ').trim()
            .split(' ').filter(Boolean);
        while (element.parentElement && element.parentElement !== section
               && words(element).length < 2) {
            element = element.parentElement;
        }
        found.push(textOf(element));
    }
    return found;
}"""


def marked_words(on: Page, heading: str, mark: str) -> list[str]:
    found = part(on, heading)
    if found.count() == 0:
        return []
    return found.first.evaluate(
        "(section, mark) => (" + _MARKED_WORDS_JS + ")([section, mark])", mark.lower()
    )


def count_shown(text: str, count: int) -> bool:
    return re.search(rf"(?<![\w.]){count}(?![\w.])", text) is not None


def stands_paths(context: Context) -> list[str]:
    project = context.open_project
    journey = server(context).journey(project)
    paths = [server(context).shown(station["path"], project) for station in journey["open_stations"]]
    if journey.get("seed_path"):
        paths.append(server(context).shown(journey["seed_path"], project))
    paths += [server(context).shown(station["path"], project) for station in journey["stations"]]
    return paths


# ---------------------------------------------------------------------------------------------
# Given


@given('the instance "{name}" holds a project folder "{project}" with a journey folder')
def instance_holds_project_folder(context: Context, name: str, project: str) -> None:
    journey = desk(context).folder(name) / "system" / "projects" / project / "journey"
    (journey / "nemawashi").mkdir(parents=True, exist_ok=True)
    (journey / "nemawashi" / "a-seed.md").write_text("# A seed, in a folder only\n", encoding="utf-8")


# ---------------------------------------------------------------------------------------------
# When


@when("the scripted journey server stops listing read_journey")
def server_stops_listing_journey(context: Context) -> None:
    on = page(context)
    on.evaluate("() => { window.__kaDeskScenarioMark = 'not reloaded'; }")
    context.scroll_before = on.evaluate(
        "() => [window.scrollX, window.scrollY, "
        "(document.scrollingElement || document.documentElement).scrollTop]"
    )
    scripted = server(context)
    scripted.tools = [READ_CHANGE_STEP, READ_WALK_STATES]
    context.changed_at = time.monotonic()
    scripted.save()


@when("the scripted journey server lists read_journey again")
def server_lists_journey_again(context: Context) -> None:
    scripted = server(context)
    scripted.tools = list(READINGS)
    context.changed_at = time.monotonic()
    scripted.save()


@when('the project "{project}" now has {count:d} entries in its trail on the scripted journey server')
def project_now_has_trail(context: Context, project: str, count: int) -> None:
    scripted = server(context)
    names = [f"walked-{letters(index)}" for index in range(count)]
    scripted.journey(project)["trail"] = [
        {
            "name": name,
            "path": "{instance_root}/system/projects/{project}/journey/shukuba/trail/" + name + ".md",
        }
        for name in names
    ]
    scripted.save()


@when('the scripted journey server now answers read_journey for "{project}" with an answer that lacks open_stations')
def server_now_answers_without_open_stations(context: Context, project: str) -> None:
    data = journey_answer()
    del data["open_stations"]
    server(context).set_answer(project, READ_JOURNEY, {"data": data})


@when('the owner puts focus on the "Copy path" beside the open station "{station}"')
def focus_copy_beside_station(context: Context, station: str) -> None:
    on = page(context)
    path = server(context).shown(station_path(station), context.open_project)
    stands = part(on, "Where the project stands").first
    line = stands.locator("li").filter(has_text=path).last
    control = line.get_by_role("button", name=re.compile(rf"^({COPY_PATH}|{COPIED})$")).first
    control.wait_for(state="visible", timeout=SCREEN_TIMEOUT_MS)
    control.focus()
    assert control.evaluate("element => element === document.activeElement"), (
        f'Focus could not be put on the "Copy path" beside {path!r}.'
    )
    context.station_path_focused = path


# ---------------------------------------------------------------------------------------------
# Then — what a part shows


@then('"{heading}" shows "{text}"')
def part_shows(context: Context, heading: str, text: str) -> None:
    on = page(context)
    wait_until(
        lambda: text in part_text(on, heading),
        SCREEN_TIMEOUT_MS,
        lambda: f"{heading!r} does not show {text!r}: {part_text(on, heading)!r}",
    )


@then('"{heading}" nowhere shows "{text}"')
def part_nowhere_shows(context: Context, heading: str, text: str) -> None:
    shown = part_text(page(context), heading)
    assert text.lower() not in shown.lower(), f"{heading!r} shows {text!r}: {shown!r}"


@then('nothing in "{heading}" is marked "old"')
def part_not_old(context: Context, heading: str) -> None:
    shown = part_text(page(context), heading)
    assert OLD.search(shown) is None, f'{heading!r} is marked "old": {shown!r}'


@then(
    '"Where the project stands" no longer shows the open station "{station}", its reached-when '
    '"{reached_when}", the seed "{seed}", the seed\'s stations, a path or "Copy path"'
)
def stands_drops_everything(context: Context, station: str, reached_when: str, seed: str) -> None:
    on = page(context)
    paths = stands_paths(context)
    held = [station, reached_when, seed, *getattr(context, "seed_stations", []), *paths]

    def shown() -> list[str]:
        text = part_text(on, "Where the project stands")
        return [value for value in held if value in text]

    wait_until(
        lambda: part_text(on, "Where the project stands") != "" and not shown(),
        SCREEN_TIMEOUT_MS,
        lambda: (
            f'"Where the project stands" still shows {shown()!r}: '
            f"{part_text(on, 'Where the project stands')!r}"
        ),
    )
    stands = part(on, "Where the project stands").first
    copies = stands.get_by_role("button", name=re.compile(rf"^({COPY_PATH}|{COPIED})$"))
    assert copies.count() == 0, '"Where the project stands" still offers "Copy path".'


@then('"Where the project stands" says in one line that the open stations and the seed cannot be shown yet')
def stands_says_cannot_be_shown(context: Context) -> None:
    on = page(context)

    def saying() -> list[str]:
        return [
            line
            for line in part_lines(on, "Where the project stands")
            if CANNOT_BE_SHOWN.search(line)
            and re.search(r"\bstations?\b", line, re.IGNORECASE)
            and re.search(r"\bseeds?\b", line, re.IGNORECASE)
        ]

    wait_until(
        lambda: bool(saying()),
        SCREEN_TIMEOUT_MS,
        lambda: (
            "No line of \"Where the project stands\" says that the open stations and the seed "
            f"cannot be shown yet: {part_lines(on, 'Where the project stands')!r}"
        ),
    )


@then('"Where the project stands" still says in one line that the finish line cannot be shown yet')
def stands_keeps_finish_line(context: Context) -> None:
    lines = part_lines(page(context), "Where the project stands")
    assert any(
        CANNOT_BE_SHOWN.search(line) and "finish line" in line.lower() for line in lines
    ), f"No line says the finish line cannot be shown yet: {lines!r}"


@then('"Where the project stands" no longer says that the open stations and the seed cannot be shown yet')
def stands_no_longer_says(context: Context) -> None:
    lines = part_lines(page(context), "Where the project stands")
    saying = [
        line
        for line in lines
        if CANNOT_BE_SHOWN.search(line)
        and (re.search(r"\bstations?\b", line, re.IGNORECASE) or re.search(r"\bseeds?\b", line, re.IGNORECASE))
    ]
    assert not saying, f"A line still says they cannot be shown: {saying!r}"


@then(
    'within 2 seconds, "Where the project stands" shows the open stations "{first}" and "{second}", '
    'each with its path and "Copy path"'
)
def stands_shows_two_stations(context: Context, first: str, second: str) -> None:
    on = page(context)
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    paths = [server(context).shown(station_path(name), context.open_project) for name in (first, second)]

    def missing() -> list[str]:
        text = part_text(on, "Where the project stands")
        return [value for value in (first, second, *paths) if value not in text]

    wait_until(
        lambda: not missing(),
        left,
        lambda: f'Within 2 seconds, "Where the project stands" did not show {missing()!r}',
    )
    stands = part(on, "Where the project stands").first
    for path in paths:
        line = stands.locator("li").filter(has_text=path).last
        control = line.get_by_role("button", name=re.compile(rf"^({COPY_PATH}|{COPIED})$"))
        assert control.count() > 0, f'No "Copy path" beside {path!r}.'


@then('"Where the project stands" shows the seed "{seed}" with its path and "Copy path"')
def stands_shows_seed(context: Context, seed: str) -> None:
    on = page(context)
    path = server(context).shown(seed_path(seed), context.open_project)
    wait_until(
        lambda: path in part_text(on, "Where the project stands"),
        SCREEN_TIMEOUT_MS,
        lambda: f"The seed's path {path!r} is not shown.",
    )
    line = part(on, "Where the project stands").first.locator("li").filter(has_text=path).last
    control = line.get_by_role("button", name=re.compile(rf"^({COPY_PATH}|{COPIED})$"))
    assert control.count() > 0, f'No "Copy path" beside {path!r}.'


@then('"Where the project stands" no longer shows the path of the open station "{station}"')
def stands_drops_station_path(context: Context, station: str) -> None:
    on = page(context)
    path = server(context).shown(station_path(station), context.open_project)
    wait_until(
        lambda: path not in part_text(on, "Where the project stands"),
        SCREEN_TIMEOUT_MS,
        lambda: f'"Where the project stands" still shows {path!r}.',
    )


@then('"Where the project stands" shows "{text}", marked "old" in words')
def stands_shows_old(context: Context, text: str) -> None:
    on = page(context)

    def holds() -> bool:
        return any(
            text in line and OLD.search(line) for line in part_lines(on, "Where the project stands")
        )

    wait_until(
        holds,
        LOST_TIMEOUT_MS,
        lambda: (
            f'"Where the project stands" does not show {text!r} marked "old": '
            f"{part_lines(on, 'Where the project stands')!r}"
        ),
    )


# ---------------------------------------------------------------------------------------------
# Then — Walked so far


@then('"Walked so far" shows {count:d} as its count of stations')
def walked_shows_count(context: Context, count: int) -> None:
    on = page(context)
    wait_until(
        lambda: count_shown(part_text(on, "Walked so far"), count),
        SCREEN_TIMEOUT_MS,
        lambda: f'"Walked so far" does not show {count}: {part_text(on, "Walked so far")!r}',
    )


@then('within 2 seconds, "Walked so far" shows {count:d} as its count of stations')
def walked_shows_count_within_two_seconds(context: Context, count: int) -> None:
    on = page(context)
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    wait_until(
        lambda: count_shown(part_text(on, "Walked so far"), count),
        left,
        lambda: f'Within 2 seconds, "Walked so far" did not show {count}: {part_text(on, "Walked so far")!r}',
    )


@then('"Walked so far" no longer shows {count:d} as its count of stations')
def walked_drops_count(context: Context, count: int) -> None:
    on = page(context)
    wait_until(
        lambda: part_text(on, "Walked so far") != ""
        and not count_shown(part_text(on, "Walked so far"), count),
        SCREEN_TIMEOUT_MS,
        lambda: f'"Walked so far" still shows {count}: {part_text(on, "Walked so far")!r}',
    )


@then('"Walked so far" shows {count:d} as its count of stations, marked "old" in words')
def walked_shows_count_old(context: Context, count: int) -> None:
    on = page(context)

    def holds() -> bool:
        return any(count_shown(line, count) and OLD.search(line) for line in part_lines(on, "Walked so far"))

    wait_until(
        holds,
        LOST_TIMEOUT_MS,
        lambda: f'"Walked so far" does not show {count} marked "old": {part_lines(on, "Walked so far")!r}',
    )


@then('"Walked so far" shows no count of 0 stations')
def walked_no_zero(context: Context) -> None:
    shown = part_text(page(context), "Walked so far")
    assert not re.search(r"(?<![\w.])0 stations?\b", shown), f'"0 stations" is shown: {shown!r}'


@then('"Walked so far" says in one line that the number of stations walked cannot be shown yet')
def walked_says_cannot_be_shown(context: Context) -> None:
    on = page(context)

    def saying() -> list[str]:
        return [
            line
            for line in part_lines(on, "Walked so far")
            if CANNOT_BE_SHOWN.search(line) and re.search(r"\bstations?\b", line, re.IGNORECASE)
        ]

    wait_until(
        lambda: bool(saying()),
        SCREEN_TIMEOUT_MS,
        lambda: (
            "No line of \"Walked so far\" says that the number of stations walked cannot be "
            f"shown yet: {part_lines(on, 'Walked so far')!r}"
        ),
    )


@then('"Walked so far" no longer says that the number of stations walked cannot be shown yet')
def walked_no_longer_says(context: Context) -> None:
    lines = part_lines(page(context), "Walked so far")
    saying = [
        line
        for line in lines
        if CANNOT_BE_SHOWN.search(line) and re.search(r"\bstations?\b", line, re.IGNORECASE)
    ]
    assert not saying, f"A line still says the number cannot be shown: {saying!r}"


@then('"Walked so far" still says in its own lines that the seeds and the changes walked cannot be shown yet')
def walked_keeps_seeds_and_changes(context: Context) -> None:
    lines = part_lines(page(context), "Walked so far")
    for word in ("seed", "change"):
        assert any(
            CANNOT_BE_SHOWN.search(line) and re.search(rf"\b{word}s?\b", line, re.IGNORECASE)
            for line in lines
        ), f"No line says the {word}s walked cannot be shown yet: {lines!r}"


# ---------------------------------------------------------------------------------------------
# Then — the words that mark a change of state


@then('no words in "{first}" or "{second}" read "just now"')
def no_just_now(context: Context, first: str, second: str) -> None:
    on = page(context)
    for heading in (first, second):
        shown = part_text(on, heading)
        assert JUST_NOW not in shown.lower(), f'{heading!r} reads "just now": {shown!r}'


@then('for {seconds:g} seconds, no words in "{first}" or "{second}" read "just now"')
def no_just_now_for(context: Context, seconds: float, first: str, second: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        no_just_now(context, first, second)
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then('words in "{heading}" read "just now"')
def part_reads_just_now(context: Context, heading: str) -> None:
    on = page(context)
    wait_until(
        lambda: JUST_NOW in part_text(on, heading).lower(),
        SCREEN_TIMEOUT_MS,
        lambda: f'No words in {heading!r} read "just now": {part_text(on, heading)!r}',
    )


def _names_back(
    context: Context, heading: str, names: tuple[str, ...]
) -> None:
    on = page(context)

    def words() -> list[str]:
        return marked_words(on, heading, JUST_NOW)

    def holds() -> bool:
        found = words()
        if not found:
            return False
        if any(CANNOT_BE_SHOWN.search(text) or COULD_NOT.search(text) for text in found):
            return False
        return any(
            all(re.search(rf"\b{name}s?\b", text, re.IGNORECASE) for name in names)
            for text in found
        )

    wait_until(
        holds,
        SCREEN_TIMEOUT_MS,
        lambda: (
            f'The words in {heading!r} that read "just now" do not name {names!r} as shown again '
            f"without saying anything could not be shown: {words()!r}"
        ),
    )


@then(
    'the words in "Where the project stands" that read "just now" name its stations and its seed, '
    "and do not say that anything could not be shown"
)
def stands_names_what_is_back(context: Context) -> None:
    _names_back(context, "Where the project stands", ("station", "seed"))


@then(
    'the words in "Walked so far" that read "just now" name its stations, and do not say that '
    "anything could not be shown"
)
def walked_names_what_is_back(context: Context) -> None:
    _names_back(context, "Walked so far", ("station",))


# ---------------------------------------------------------------------------------------------
# Then — focus, scrolling and reloading


@then('focus is inside "{heading}", on an element still on the page, and not on the page itself')
def focus_inside_part(context: Context, heading: str) -> None:
    on = page(context)
    section = part(on, heading).first

    def inside() -> bool:
        return section.evaluate(
            """(section) => {
                const element = document.activeElement;
                if (!element || element === document.body || element === document.documentElement)
                    return false;
                return element.isConnected && section.contains(element);
            }"""
        )

    wait_until(
        inside,
        10_000,
        lambda: on.evaluate(
            "() => 'Focus is on ' + (document.activeElement ? document.activeElement.outerHTML.slice(0, 200) : 'nothing')"
        ),
    )


@then("the screen has not scrolled")
def not_scrolled(context: Context) -> None:
    now = page(context).evaluate(
        "() => [window.scrollX, window.scrollY, "
        "(document.scrollingElement || document.documentElement).scrollTop]"
    )
    assert now == context.scroll_before, f"The screen scrolled from {context.scroll_before} to {now}."


@then("the page was not reloaded")
def not_reloaded(context: Context) -> None:
    mark = page(context).evaluate("() => window.__kaDeskScenarioMark || null")
    assert mark == "not reloaded", "The page was reloaded."


# ---------------------------------------------------------------------------------------------
# Then — the line under a step that shares its name


_RUN_LINES_JS = """(value) => {
    const textOf = """ + _TEXT_OF_JS + """;
    const lines = [];
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const seen = new Set();
    while (walker.nextNode()) {
        const node = walker.currentNode;
        if (!node.textContent.includes(value)) continue;
        const item = node.parentElement.closest('li') || node.parentElement;
        if (seen.has(item)) continue;
        seen.add(item);
        const copy = item.cloneNode(true);
        for (const nested of copy.querySelectorAll('ul, ol, button, [role=button]')) nested.remove();
        lines.push(textOf(copy));
    }
    return lines;
}"""


@then(
    'a line shows each of these run names exactly as given, and none of those lines holds a form of '
    '"run" in its own words'
)
def run_lines_hold_no_run(context: Context) -> None:
    assert context.table is not None
    on = page(context)
    for row in context.table:
        value = row["run"]
        wait_until(
            lambda: bool(on.evaluate(_RUN_LINES_JS, value)),
            SCREEN_TIMEOUT_MS,
            lambda: f"No line shows {value!r}.",
        )
        lines = on.evaluate(_RUN_LINES_JS, value)
        for line in lines:
            assert value in line, f"{value!r} is not shown exactly as given: {line!r}"
            own = line.replace(value, " ")
            assert RUN_WORD.search(own) is None, (
                f'The line that shows {value!r} holds a form of "run" in its own words: {line!r}'
            )


# ---------------------------------------------------------------------------------------------
# Then — "Open the project" in the project list over the project view

OPEN_THE_PROJECT = "Open the project"
STEADY_SECONDS = 1.5

# Whether a control with exactly this name is shown and can be pressed, read in one look at the
# page, so that a control the list draws again while it is read is never waited on.
_OFFERED_JS = """(controls) => controls.some((control) =>
    control.getClientRects().length > 0
    && !control.disabled
    && control.getAttribute('aria-disabled') !== 'true')"""


def open_is_offered(on: Page) -> bool:
    controls = on.get_by_role("button", name=OPEN_THE_PROJECT, exact=True)
    return bool(controls.evaluate_all(_OFFERED_JS))


@then('the project list offers "Open the project"')
def list_offers_open(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: open_is_offered(on),
        SCREEN_TIMEOUT_MS,
        lambda: '"Open the project" is not offered.',
    )


@then('the project list does not offer "Open the project", and goes on not offering it')
def list_withholds_open(context: Context) -> None:
    on = page(context)
    steady_since: list[float] = []

    def steady() -> bool:
        if open_is_offered(on):
            steady_since.clear()
            return False
        if not steady_since:
            steady_since.append(time.monotonic())
        return time.monotonic() - steady_since[0] >= STEADY_SECONDS

    wait_until(steady, SCREEN_TIMEOUT_MS, lambda: '"Open the project" is still offered.')
