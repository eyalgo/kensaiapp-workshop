"""The steps of the scenarios in which the owner names a project, opens it and keeps reading it.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). A step looks at what the page shows, at the settings file,
at what ka-desk writes on standard error, and at what the scripted server was asked and how it was
started.

The words a step looks for on the screen are only the ones the change's spec pins (its Locked
Answers, Gap 15): "Project name", "Open the project", "Nothing waits on you that ka-desk can show",
"Walk running", "State cannot be shown yet", "Nothing is running", "No station is open", "No seed is
picked", "open", "old", "Reading again", "Copy path" and "Copied", and the words the scripted server
itself gives. Every other sentence on the screen is the change's text, and no step names it.
"""

from __future__ import annotations

import json
import re
import time
from collections.abc import Callable
from pathlib import Path

from behave import given, then, when
from behave.runner import Context
from journey_server_fixture import (
    ScriptedServer,
    journey_answer,
    letters,
    seed_path,
    station_path,
)
from ka_desk import Desk, new_desk
from playwright.sync_api import Locator, Page, expect
from scripted_journey_server import READ_CHANGE_STEP, READ_JOURNEY, READ_WALK_STATES, READINGS

PROJECT_NAME = "Project name"
OPEN_THE_PROJECT = "Open the project"
NOTHING_WAITS = "Nothing waits on you that ka-desk can show"
COPY_PATH = "Copy path"
COPIED = "Copied"
REMOVE = "Remove from the list"
CHOOSE_INSTANCE = "Choose an instance folder…"
FIRST_USE_HEADING = "Add a KensaiApp instance"
READING_AGAIN = "Reading again"
OLD = re.compile(r"\bold\b", re.IGNORECASE)
ROLES = (
    "Product Owner",
    "Tech Lead",
    "Architect",
    "Developer",
    "Senior Engineer",
    "Scrum Master",
    "Content Editor",
)

SCREEN_TIMEOUT_MS = 60_000
FIELD_TIMEOUT_MS = 20_000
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


def button(on: Page | Locator, label: str) -> Locator:
    return on.get_by_role("button", name=label, exact=True)


def field(on: Page) -> Locator:
    return on.get_by_role("textbox", name=PROJECT_NAME)


def body_text(on: Page) -> str:
    return on.locator("body").inner_text()


def banner(on: Page) -> Locator:
    return on.get_by_role("banner").first


def header_project(on: Page, project: str) -> Locator:
    return (
        banner(on)
        .locator("button, a[href], [role=button], [role=link]")
        .filter(has_text=project)
        .first
    )


def wait_until(check: Callable[[], bool], timeout_ms: int, failure: Callable[[], str]) -> None:
    deadline = time.monotonic() + timeout_ms / 1000
    while True:
        if check():
            return
        if time.monotonic() >= deadline:
            raise AssertionError(failure())
        time.sleep(POLL_SECONDS)


def is_offered(control: Locator) -> bool:
    if control.count() == 0:
        return False
    first = control.first
    if not first.is_visible() or first.is_disabled():
        return False
    return first.get_attribute("aria-disabled") != "true"


def focus_is_in_field(on: Page) -> bool:
    return field(on).first.evaluate("element => element === document.activeElement")


def wait_for_list_with_field(on: Page) -> None:
    expect(button(on, REMOVE).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    expect(field(on).first).to_be_visible(timeout=FIELD_TIMEOUT_MS)


def wait_for_project_view(on: Page, project: str, instance: str, timeout: int) -> None:
    expect(on.get_by_text(NOTHING_WAITS).first).to_be_visible(timeout=timeout)
    expect(field(on)).to_have_count(0, timeout=timeout)
    expect(banner(on)).to_contain_text("KensaiApp", timeout=timeout)
    expect(banner(on)).to_contain_text(instance, timeout=timeout)
    expect(banner(on)).to_contain_text(project, timeout=timeout)


def type_into_field(on: Page, text: str) -> None:
    box = field(on).first
    expect(box).to_be_visible(timeout=FIELD_TIMEOUT_MS)
    box.click()
    box.fill("")
    box.press_sequentially(text)


def log_lines(context: Context) -> list[str]:
    running = desk(context).running
    assert running is not None, "ka-desk is not running, so nothing it writes can be read."
    return list(running.errors)


def copy_beside(on: Page, text: str) -> Locator:
    """The "Copy path" control nearest the element that shows `text`."""
    shown = on.get_by_text(text, exact=False).last
    expect(shown).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    row = shown.locator("xpath=ancestor-or-self::*[.//button or .//*[@role='button']][1]")
    return row.get_by_role("button", name=re.compile(rf"^({COPY_PATH}|{COPIED})$"))


def announced(on: Page, text: str) -> bool:
    return on.evaluate(
        """(text) => {
            const live = '[aria-live]:not([aria-live="off"]), [role=alert], [role=status], [role=log]';
            for (const element of document.querySelectorAll('body *')) {
              if (!element.textContent.includes(text)) continue;
              if (element.closest(live)) return true;
            }
            return false;
        }""",
        text,
    )


def settings_json(context: Context) -> dict:
    return json.loads(desk(context).the_settings_file().read_text(encoding="utf-8"))


def open_named_project(context: Context, name: str, project: str) -> None:
    mac = desk(context)
    on = page(context)
    expect(button(on, CHOOSE_INSTANCE)).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    mac.answer_chooser_with(mac.folder(name))
    button(on, CHOOSE_INSTANCE).click()
    wait_for_list_with_field(on)
    type_into_field(on, project)
    wait_until(
        lambda: is_offered(button(on, OPEN_THE_PROJECT)),
        SCREEN_TIMEOUT_MS,
        lambda: '"Open the project" is not offered.',
    )
    field(on).first.press("Enter")
    wait_for_project_view(on, project, name, SCREEN_TIMEOUT_MS)


# ---------------------------------------------------------------------------------------------
# Given — the instance's core, and what its scripted journey server answers


@given('a host instance "{name}" whose core/ folder holds a scripted journey server')
def a_host_with_scripted_server(context: Context, name: str) -> None:
    mac = desk(context)
    instance = mac.folder(name)
    scripted = ScriptedServer(
        control=mac.scratch / "journey-servers" / name,
        instance=instance,
        core=instance / "core",
    )
    scripted.write_core()
    context.scripted_server = scripted
    context.instance_name = name


@given('the scripted journey server knows the project "{project}"')
def server_knows(context: Context, project: str) -> None:
    server(context).know(project)


@given('the project "{project}" has {count:d} entries in its trail')
def project_has_trail(context: Context, project: str, count: int) -> None:
    scripted = server(context)
    names = [f"walked-{letters(index)}" for index in range(count)]
    scripted.journey(project)["trail"] = [
        {"name": name, "path": "{instance_root}/system/projects/{project}/journey/shukuba/trail/" + name + ".md"}
        for name in names
    ]
    scripted.save()


@given('the project "{project}" has the open station "{station}", reached when "{reached_when}"')
def project_has_open_station_reached_when(
    context: Context, project: str, station: str, reached_when: str
) -> None:
    scripted = server(context)
    scripted.journey(project)["open_stations"].append(
        {"name": station, "path": station_path(station), "reached_when": reached_when}
    )
    scripted.save()


@given('the project "{project}" has the open station "{station}", with no reached-when')
def project_has_open_station_without_reached_when(
    context: Context, project: str, station: str
) -> None:
    scripted = server(context)
    scripted.journey(project)["open_stations"].append(
        {"name": station, "path": station_path(station), "reached_when": None}
    )
    scripted.save()


@given('the project "{project}" has a picked seed "{seed}" whose stations are')
def project_has_picked_seed(context: Context, project: str, seed: str) -> None:
    assert context.table is not None
    scripted = server(context)
    journey = scripted.journey(project)
    journey["seed_picked"] = True
    journey["seed_path"] = seed_path(seed)
    journey["stations"] = [
        {"name": row["station"], "ticked": row["ticked"] == "yes", "path": station_path(row["station"])}
        for row in context.table
    ]
    scripted.save()
    context.seed_stations = [row["station"] for row in context.table]


@given('the scripted journey server takes {seconds:g} seconds to answer {tool} for "{project}"')
def server_is_slow(context: Context, seconds: float, tool: str, project: str) -> None:
    assert tool in READINGS, tool
    server(context).set_delay(project, tool, seconds)


@given('the scripted journey server refuses read_journey for "{project}" with "{text}"')
@when('the scripted journey server refuses read_journey for "{project}" with "{text}"')
def server_refuses(context: Context, project: str, text: str) -> None:
    server(context).set_answer(project, READ_JOURNEY, {"refusal": text})


@given('the scripted journey server answers read_journey for "{project}" with {answer}')
def server_answers_badly(context: Context, project: str, answer: str) -> None:
    data = journey_answer()
    if answer == "a line that is not JSON":
        server(context).set_answer(project, READ_JOURNEY, {"raw": "this line is not JSON {"})
        return
    if answer == "an answer that lacks open_stations":
        del data["open_stations"]
    elif answer == "an answer whose seed_picked is a string":
        data["seed_picked"] = "no"
    else:
        raise AssertionError(f"No such answer: {answer}")
    server(context).set_answer(project, READ_JOURNEY, {"data": data})


@given('the scripted journey server reads the change "{change}" as running for "{project}", waiting on')
def server_reads_change_running(context: Context, change: str, project: str) -> None:
    assert context.table is not None
    steps = [{"step": row["step"], "run": row["run"]} for row in context.table]
    server(context).set_change(project, status="running", change=change, steps=steps)


@given('the scripted journey server reads the change walk\'s state for "{project}" as "{status}"')
def server_reads_change_status(context: Context, project: str, status: str) -> None:
    server(context).set_change(project, status=status)


@given('the scripted journey server reads the walk as running for "{project}"')
def server_reads_walk_running(context: Context, project: str) -> None:
    server(context).set_walks_running(project, {"walk": [{"step": "specs", "run": "specs"}]})


@given('the scripted journey server also lists the tools "{first}" and "{second}"')
def server_lists_more(context: Context, first: str, second: str) -> None:
    scripted = server(context)
    scripted.tools = [*READINGS, first, second]
    scripted.save()


@given("the scripted journey server lists only read_change_step and read_walk_states")
def server_lists_no_read_journey(context: Context) -> None:
    scripted = server(context)
    scripted.tools = [READ_CHANGE_STEP, READ_WALK_STATES]
    scripted.save()


@given("the scripted journey server cannot be started")
def server_cannot_start(context: Context) -> None:
    server(context).set_down(True)


@given('ka-desk has opened the project "{project}" of "{name}" and has been quit')
def ka_desk_has_opened_a_project(context: Context, project: str, name: str) -> None:
    mac = desk(context)
    mac.open()
    open_named_project(context, name, project)
    mac.quit()
    mac.settings_path = mac.the_settings_file()
    mac.settings_bytes = mac.settings_path.read_bytes()


# ---------------------------------------------------------------------------------------------
# When — what the owner does, and what changes on the scripted server


@when('the owner types "{text}" into the "Project name" field and presses Enter')
def type_and_enter(context: Context, text: str) -> None:
    on = page(context)
    wait_for_list_with_field(on)
    type_into_field(on, text)
    wait_until(
        lambda: is_offered(button(on, OPEN_THE_PROJECT)),
        SCREEN_TIMEOUT_MS,
        lambda: '"Open the project" is not offered.',
    )
    context.entered_at = time.monotonic()
    field(on).first.press("Enter")


@when('the owner types "{text}" into the "Project name" field')
def type_only(context: Context, text: str) -> None:
    on = page(context)
    wait_for_list_with_field(on)
    type_into_field(on, text)


@when('the owner presses Enter in the "Project name" field')
def enter_in_field(context: Context) -> None:
    on = page(context)
    field(on).first.press("Enter")


@when("the owner opens the project list from the header's project")
def open_list_from_header(context: Context) -> None:
    on = page(context)
    project = context.open_project
    control = header_project(on, project)
    expect(control).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    context.title_before = on.title()
    control.click()


@when("the owner copies the path of the seed")
def copy_seed_path(context: Context) -> None:
    on = page(context)
    shown = server(context).shown(seed_path(context.seed_name), context.open_project)
    copy_beside(on, shown).first.click()


@when('the owner puts focus on the first "Copy path"')
def focus_first_copy(context: Context) -> None:
    on = page(context)
    control = button(on, COPY_PATH).first
    expect(control).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    control.focus()
    on.evaluate(
        """() => {
            window.__kaDeskScenarioMark = 'not reloaded';
            window.__kaDeskScenarioFocus = document.activeElement;
            window.__kaDeskScenarioFocusHtml = document.activeElement.outerHTML;
        }"""
    )


@when('the project "{project}" gains the open station "{station}" on the scripted journey server')
def project_gains_station(context: Context, project: str, station: str) -> None:
    scripted = server(context)
    scripted.journey(project)["open_stations"].append(
        {"name": station, "path": station_path(station), "reached_when": None}
    )
    context.changed_at = time.monotonic()
    scripted.save()


@when("the scripted journey server's process exits, and it cannot be started again")
def server_exits(context: Context) -> None:
    server(context).set_down(True)


@when("the scripted journey server can be started again")
def server_can_start(context: Context) -> None:
    context.changed_at = time.monotonic()
    server(context).set_down(False)


@when("the scripted journey server stops answering")
def server_hangs(context: Context) -> None:
    server(context).set_hanging(True)


@when("the scripted journey server stops listing read_walk_states")
def server_stops_listing_walk_states(context: Context) -> None:
    scripted = server(context)
    scripted.tools = [READ_JOURNEY, READ_CHANGE_STEP]
    scripted.save()


@when("the scripted journey server lists read_walk_states again")
def server_lists_walk_states_again(context: Context) -> None:
    scripted = server(context)
    scripted.tools = list(READINGS)
    context.changed_at = time.monotonic()
    scripted.save()


# ---------------------------------------------------------------------------------------------
# Then — the project list and its field


@then('the project list shows an empty "Project name" field, with focus in it')
def empty_field_with_focus(context: Context) -> None:
    on = page(context)
    wait_for_list_with_field(on)
    expect(field(on).first).to_have_value("")
    expect(field(on).first).to_be_focused(timeout=SCREEN_TIMEOUT_MS)


@then('the project list shows no "Project name" field')
def no_field(context: Context) -> None:
    on = page(context)
    expect(button(on, REMOVE).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    expect(field(on)).to_have_count(0)


@then('"Open the project" is not offered')
def open_not_offered(context: Context) -> None:
    on = page(context)
    control = button(on, OPEN_THE_PROJECT)
    wait_until(
        lambda: not is_offered(control),
        SCREEN_TIMEOUT_MS,
        lambda: '"Open the project" is offered.',
    )


@then('"Open the project" is offered')
def open_offered(context: Context) -> None:
    on = page(context)
    control = button(on, OPEN_THE_PROJECT)
    wait_until(
        lambda: is_offered(control),
        SCREEN_TIMEOUT_MS,
        lambda: '"Open the project" is not offered.',
    )


@then('"Remove from the list" is offered')
def remove_offered(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: is_offered(button(on, REMOVE)),
        SCREEN_TIMEOUT_MS,
        lambda: '"Remove from the list" is not offered.',
    )


@then('the "Project name" field holds "{text}", with focus in it')
def field_holds_with_focus(context: Context, text: str) -> None:
    on = page(context)
    expect(field(on).first).to_have_value(text, timeout=SCREEN_TIMEOUT_MS)
    expect(field(on).first).to_be_focused(timeout=SCREEN_TIMEOUT_MS)


@then('the "Project name" field holds "{text}"')
def field_holds(context: Context, text: str) -> None:
    expect(field(page(context)).first).to_have_value(text, timeout=SCREEN_TIMEOUT_MS)


@then('the "Project name" field is empty, with focus in it')
def field_empty_with_focus(context: Context) -> None:
    on = page(context)
    expect(field(on).first).to_have_value("", timeout=SCREEN_TIMEOUT_MS)
    expect(field(on).first).to_be_focused(timeout=SCREEN_TIMEOUT_MS)


@then("the scripted journey server was asked to read no project")
def no_project_read(context: Context) -> None:
    time.sleep(2)
    asked = [call for call in server(context).tool_calls() if call.get("name") == READ_JOURNEY]
    assert not asked, f"read_journey was called: {asked}"


@then('while "{project}" is being read, the project list names it')
def being_read(context: Context, project: str) -> None:
    on = page(context)
    expect(field(on).first).to_be_visible()
    wait_until(
        lambda: project in body_text(on),
        1_000,
        lambda: f"While {project!r} is read, the list does not name it: {body_text(on)!r}",
    )
    expect(field(on).first).to_be_visible()


@then('the refusal "{text}" shows under the instance as text, and is announced')
def refusal_shows(context: Context, text: str) -> None:
    on = page(context)
    expect(on.locator("body")).to_contain_text(text, timeout=SCREEN_TIMEOUT_MS)
    expect(button(on, REMOVE).first).to_be_visible()
    wait_until(
        lambda: announced(on, text),
        5_000,
        lambda: "The refusal is not inside a live region, so it is not announced.",
    )


@then('"{name}" is not marked "Missing"')
def not_missing(context: Context, name: str) -> None:
    text = body_text(page(context))
    assert name in text, text
    assert not re.search(r"\bMissing\b", text), f'"Missing" is shown: {text!r}'


@then('the screen nowhere says "no journey yet"')
def no_journey_yet_nowhere(context: Context) -> None:
    on = page(context)
    for text in (body_text(on), on.title()):
        assert "no journey yet" not in text.lower(), f'"no journey yet" is shown: {text!r}'


@then('after {seconds:g} seconds, the screen still nowhere shows "{first}" or "{second}"')
def still_nowhere(context: Context, seconds: float, first: str, second: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        for text in (body_text(on), on.title()):
            for word in (first, second):
                assert word not in text, f"{word!r} is shown: {text!r}"
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS)


@then('the log names the project "{project}", and no log line holds the words "{text}"')
def log_names_without_words(context: Context, project: str, text: str) -> None:
    log_names(context, project)
    holding = [line for line in log_lines(context) if text in line]
    assert not holding, f"A log line holds the refusal's words: {holding}"


@then('the log names the project "{project}"')
def log_names(context: Context, project: str) -> None:
    wait_until(
        lambda: any(project in line for line in log_lines(context)),
        10_000,
        lambda: f"No line on standard error names {project!r}: {log_lines(context)[-20:]}",
    )


@then('no project opens, and the "Project name" field holds "{text}", with focus in it')
def no_project_opens(context: Context, text: str) -> None:
    on = page(context)
    time.sleep(3)
    expect(on.get_by_text(NOTHING_WAITS)).to_have_count(0)
    expect(field(on).first).to_be_visible()
    expect(field(on).first).to_have_value(text)
    expect(field(on).first).to_be_focused()


@then("after {seconds:g} seconds, the body is still the first-use screen")
def still_first_use(context: Context, seconds: float) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        expect(on.get_by_text(NOTHING_WAITS)).to_have_count(0)
        time.sleep(POLL_SECONDS)
    expect(on.get_by_role("heading", name=FIRST_USE_HEADING)).to_be_visible()
    expect(button(on, CHOOSE_INSTANCE)).to_be_visible()


@then("after {seconds:g} seconds, the body is still the project list")
def still_project_list(context: Context, seconds: float) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        expect(on.get_by_text(NOTHING_WAITS)).to_have_count(0)
        time.sleep(POLL_SECONDS)
    expect(button(on, REMOVE).first).to_be_visible()
    expect(field(on).first).to_be_visible()


# ---------------------------------------------------------------------------------------------
# Then — the project view


@then('the project view is the body, on the project "{project}" of "{name}"')
def project_view_is_the_body(context: Context, project: str, name: str) -> None:
    wait_for_project_view(page(context), project, name, SCREEN_TIMEOUT_MS)
    context.open_project = project


@then('within 2 seconds, the project view is the body, on the project "{project}" of "{name}"')
def project_view_within_two_seconds(context: Context, project: str, name: str) -> None:
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    wait_for_project_view(page(context), project, name, left)
    context.open_project = project


@then('after {seconds:g} seconds, the project view is still on "{project}", and "{other}" shows nowhere')
def still_on(context: Context, seconds: float, project: str, other: str) -> None:
    on = page(context)
    deadline = time.monotonic() + seconds
    while True:
        assert other not in body_text(on), f"{other!r} is shown: {body_text(on)!r}"
        assert other not in on.title(), f"{other!r} is in the title: {on.title()!r}"
        if time.monotonic() >= deadline:
            break
        time.sleep(POLL_SECONDS)
    expect(banner(on)).to_contain_text(project)
    expect(on.get_by_text(NOTHING_WAITS).first).to_be_visible()


@then("focus is inside the project view, not on the page itself")
def focus_inside_view(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: on.evaluate(
            "() => !!document.activeElement && document.activeElement !== document.body"
            " && document.activeElement !== document.documentElement"
        ),
        10_000,
        lambda: "Focus is on the page itself.",
    )


@then('the settings file\'s last-open selection is "{project}" of "{name}"')
def last_open_is(context: Context, project: str, name: str) -> None:
    mac = desk(context)
    expected = {"instance": str(mac.folder(name)), "project": project}
    wait_until(
        lambda: settings_json(context).get("last_open") == expected,
        10_000,
        lambda: f"The setting's last-open selection is {settings_json(context).get('last_open')!r}",
    )


@then('the project view shows the open station "{station}", reached when "{reached_when}", with its path and "Copy path"')
def shows_open_station_in_full(
    context: Context, station: str, reached_when: str
) -> None:
    on = page(context)
    expect(on.locator("body")).to_contain_text(station, timeout=SCREEN_TIMEOUT_MS)
    expect(on.locator("body")).to_contain_text(reached_when)
    path = server(context).shown(station_path(station), context.open_project)
    expect(on.locator("body")).to_contain_text(path)
    expect(copy_beside(on, path).first).to_be_visible()


@then('the project view shows the open station "{station}", marked "old" in words')
def shows_station_old(context: Context, station: str) -> None:
    on = page(context)
    expect(on.locator("body")).to_contain_text(station)
    wait_until(
        lambda: OLD.search(body_text(on)) is not None,
        LOST_TIMEOUT_MS,
        lambda: f'No part is marked "old": {body_text(on)!r}',
    )
    expect(on.locator("body")).to_contain_text(station)


@then('the project view shows the open station "{station}"')
def shows_station(context: Context, station: str) -> None:
    expect(page(context).locator("body")).to_contain_text(station, timeout=SCREEN_TIMEOUT_MS)


@then('within 2 seconds, the project view shows the open station "{station}"')
def shows_station_within_two_seconds(context: Context, station: str) -> None:
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    expect(page(context).locator("body")).to_contain_text(station, timeout=left)


@then("the page was not reloaded, and focus has not moved")
def not_reloaded_focus_kept(context: Context) -> None:
    on = page(context)
    kept = on.evaluate(
        """() => {
            const now = document.activeElement;
            const before = window.__kaDeskScenarioFocus;
            return {
              mark: window.__kaDeskScenarioMark || null,
              same: !!before && (now === before
                || (!before.isConnected && !!now && now !== document.body
                    && now.outerHTML === window.__kaDeskScenarioFocusHtml)),
            };
        }"""
    )
    assert kept["mark"] == "not reloaded", "The page was reloaded."
    assert kept["same"], "Focus moved when the reading changed."


@then('the project view names the seed "{seed}" with its path and "Copy path", and lists its stations in order')
def names_seed(context: Context, seed: str) -> None:
    assert context.table is not None
    on = page(context)
    context.seed_name = seed
    path = server(context).shown(seed_path(seed), context.open_project)
    expect(on.locator("body")).to_contain_text(path, timeout=SCREEN_TIMEOUT_MS)
    expect(copy_beside(on, path).first).to_be_visible()
    text = body_text(on)
    position = text.find(path)
    for row in context.table:
        found = text.find(row["station"], position + 1)
        assert found > position, (
            f"The seed's station {row['station']!r} is not listed after what comes before it: {text!r}"
        )
        position = found


@then('the seed\'s station "{station}" is marked "open" in words, and no other of its stations is')
def seed_station_open(context: Context, station: str) -> None:
    on = page(context)
    path = server(context).shown(seed_path(context.seed_name), context.open_project)
    # For each of the seed's stations shown after the seed's path, the widest element around its
    # name that names no other of the seed's stations: the station's own row.
    rows = on.evaluate(
        """([path, names]) => {
            const after = (node, mark) =>
              !!(mark.compareDocumentPosition(node) & Node.DOCUMENT_POSITION_FOLLOWING);
            const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
            let mark = null;
            const texts = [];
            while (walker.nextNode()) texts.push(walker.currentNode);
            mark = texts.find(node => node.textContent.includes(path)) || null;
            if (!mark) return null;
            const rows = {};
            for (const name of names) {
              const node = texts.find(text => after(text, mark) && text.textContent.includes(name));
              if (!node) { rows[name] = null; continue; }
              let row = node.parentElement;
              while (row.parentElement) {
                const wider = row.parentElement.innerText || '';
                if (names.some(other => other !== name && wider.includes(other))) break;
                row = row.parentElement;
              }
              rows[name] = row.innerText;
            }
            return rows;
        }""",
        [path, context.seed_stations],
    )
    assert rows is not None, f"The seed's path {path!r} is not shown."
    for name in context.seed_stations:
        row = rows.get(name)
        assert row is not None, f"The seed's station {name!r} is not shown after the seed's path."
        marked = re.search(r"\bopen\b", row, re.IGNORECASE) is not None
        if name == station:
            assert marked, f'The seed\'s station {name!r} is not marked "open": {row!r}'
        else:
            assert not marked, f'The seed\'s station {name!r} is marked "open": {row!r}'


@then("the project view counts {ticked:d} of the seed's {total:d} stations as ticked")
def counts_ticked(context: Context, ticked: int, total: int) -> None:
    text = body_text(page(context))
    assert re.search(rf"\b{ticked}\b\D{{0,40}}\b{total}\b", text), (
        f"No count says {ticked} of {total}: {text!r}"
    )


@then('the project view shows "{first}" and "{second}"')
def shows_two(context: Context, first: str, second: str) -> None:
    body = page(context).locator("body")
    expect(body).to_contain_text(first, timeout=SCREEN_TIMEOUT_MS)
    expect(body).to_contain_text(second, timeout=SCREEN_TIMEOUT_MS)


@then('the project view shows "{text}"')
def shows_one(context: Context, text: str) -> None:
    expect(page(context).locator("body")).to_contain_text(text, timeout=SCREEN_TIMEOUT_MS)


@then('the project view does not yet show "{text}"')
def not_yet_shown(context: Context, text: str) -> None:
    assert text not in body_text(page(context)), f"{text!r} is shown before both readings answered."


@then('the screen nowhere shows "{text}"')
def nowhere(context: Context, text: str) -> None:
    on = page(context)
    assert text not in body_text(on), f"{text!r} is shown: {body_text(on)!r}"
    assert text not in on.title(), f"{text!r} is in the title: {on.title()!r}"


@then("the project view shows {count:d} as the trail's count of stations")
def trail_count(context: Context, count: int) -> None:
    on = page(context)
    wait_until(
        lambda: re.search(rf"(?<![\w.]){count}(?![\w.])", body_text(on)) is not None,
        SCREEN_TIMEOUT_MS,
        lambda: f"No count of {count} is shown: {body_text(on)!r}",
    )


@then("the project view shows the path of the change walk's state file, with \"Copy path\"")
def shows_state_file(context: Context) -> None:
    on = page(context)
    path = server(context).shown(
        "{instance_root}/system/logs/chain-{project}-state.json", context.open_project
    )
    expect(on.locator("body")).to_contain_text(path, timeout=SCREEN_TIMEOUT_MS)
    expect(copy_beside(on, path).first).to_be_visible()


@then("the screen names no role")
def no_role(context: Context) -> None:
    text = body_text(page(context))
    for role in ROLES:
        assert role.lower() not in text.lower(), f"The role {role!r} is named: {text!r}"
    assert not re.search(r"\bQA\b", text), f"The role QA is named: {text!r}"


@then('the header reads "{state}", marked "old" in words')
def header_reads_old(context: Context, state: str) -> None:
    on = page(context)
    expect(banner(on)).to_contain_text(state, timeout=LOST_TIMEOUT_MS)
    wait_until(
        lambda: OLD.search(banner(on).inner_text()) is not None,
        LOST_TIMEOUT_MS,
        lambda: f'The header is not marked "old": {banner(on).inner_text()!r}',
    )
    expect(banner(on)).to_contain_text(state)


@then('within 2 seconds, the header reads "{state}"')
def header_reads_within_two_seconds(context: Context, state: str) -> None:
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    expect(banner(page(context))).to_contain_text(state, timeout=left)


@then('the header reads "{state}"')
def header_reads(context: Context, state: str) -> None:
    expect(banner(page(context))).to_contain_text(state, timeout=SCREEN_TIMEOUT_MS)


@then('the window\'s title names "{project}" and "{state}", marked "old" in words')
def title_names_old(context: Context, project: str, state: str) -> None:
    on = page(context)
    wait_until(
        lambda: project in on.title() and state in on.title() and OLD.search(on.title()) is not None,
        LOST_TIMEOUT_MS,
        lambda: f'The title does not name {project!r} and {state!r} marked "old": {on.title()!r}',
    )


@then('the window\'s title names "{project}" and "{state}"')
def title_names(context: Context, project: str, state: str) -> None:
    on = page(context)
    wait_until(
        lambda: project in on.title() and state in on.title(),
        SCREEN_TIMEOUT_MS,
        lambda: f"The title does not name {project!r} and {state!r}: {on.title()!r}",
    )


@then('"Reading again" shows, and no "old" mark is left')
def reading_again(context: Context) -> None:
    on = page(context)
    expect(on.get_by_text(READING_AGAIN).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    wait_until(
        lambda: OLD.search(body_text(on)) is None and OLD.search(on.title()) is None,
        SCREEN_TIMEOUT_MS,
        lambda: f'An "old" mark is left: {on.title()!r} {body_text(on)!r}',
    )


# ---------------------------------------------------------------------------------------------
# Then — the list over the project view, and the header's controls


@then('the project list opens below the header, over the project view, with focus on the line that names "{project}" as open now')
def list_over_view(context: Context, project: str) -> None:
    on = page(context)
    expect(field(on).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    expect(field(on).first).to_have_value("")
    expect(banner(on)).to_be_visible()
    expect(banner(on)).to_contain_text(project)
    assert on.get_by_text(NOTHING_WAITS).count() > 0, "The project view is no longer behind the list."
    wait_until(
        lambda: on.evaluate(
            """(project) => {
                const element = document.activeElement;
                if (!element || element === document.body) return false;
                if (element.closest('[role=banner], header')) return false;
                return (element.innerText || element.textContent || '').includes(project);
            }""",
            project,
        ),
        10_000,
        lambda: f"Focus is not on the line that names {project!r} as open now.",
    )


@then("the window's title is as it was before the list opened")
def title_unchanged(context: Context) -> None:
    on = page(context)
    assert on.title() == context.title_before, f"{on.title()!r} != {context.title_before!r}"


@then("the project list closes, and focus is back on the header's project")
def list_closes_focus_header(context: Context) -> None:
    on = page(context)
    expect(field(on)).to_have_count(0, timeout=SCREEN_TIMEOUT_MS)
    expect(header_project(on, context.open_project)).to_be_focused(timeout=SCREEN_TIMEOUT_MS)


@then("the project list opens over the project view")
def list_opens_over_view(context: Context) -> None:
    on = page(context)
    expect(field(on).first).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    expect(banner(on)).to_contain_text(context.open_project)


# ---------------------------------------------------------------------------------------------
# Then — how the journey server was started and what it was asked


@then(
    "the scripted journey server was started once, through the core's tools/locked_python.sh "
    "with mcp/kensaiapp_server.py, with no --role, no KENSAIAPP_SEAT and the login shell's PATH"
)
def started_through_the_core(context: Context) -> None:
    scripted = server(context)
    mac = desk(context)
    starts = scripted.starts()
    assert len(starts) == 1, f"The server was started {len(starts)} times: {starts}"
    start = starts[0]
    arguments = start["arguments"]
    launcher = (scripted.core / "tools" / "locked_python.sh").resolve()
    program = (scripted.core / "mcp" / "kensaiapp_server.py").resolve()
    assert Path(arguments[0]).resolve() == launcher, f"It was started through {arguments[0]!r}."
    assert len(arguments) > 1 and Path(arguments[1]).resolve() == program, (
        f"The start line did not name the core's server: {arguments}"
    )
    assert not start["role_given"], f"--role was given: {arguments}"
    assert not start["seat_given"], "KENSAIAPP_SEAT was set."
    assert start["path"] == str(mac.login_path_folder), (
        f"The server's PATH is {start['path']!r}, not the login shell's."
    )


@then('every reading called named "{name}" as instance_root and "{project}" as project')
def calls_name_instance(context: Context, name: str, project: str) -> None:
    instance = str(desk(context).folder(name))
    calls = server(context).tool_calls()
    assert calls, "No tool was called."
    for call in calls:
        arguments = call.get("arguments") or {}
        assert arguments.get("instance_root") == instance, f"A call named another root: {call}"
        assert arguments.get("project") == project, f"A call named another project: {call}"


@then("no tool but the three readings was called")
def only_readings_called(context: Context) -> None:
    others = [call for call in server(context).tool_calls() if call.get("name") not in READINGS]
    assert not others, f"Tools beyond the three readings were called: {others}"


@then("the screen offers no move control and no answer field")
def no_move_no_answer_field(context: Context) -> None:
    on = page(context)
    for role in ("textbox", "searchbox", "combobox", "spinbutton"):
        expect(on.get_by_role(role)).to_have_count(0)
    text = body_text(on)
    for word in ("ask_shukuba_retire", "start_walk"):
        assert word not in text, f"{word!r} is shown: {text!r}"
