"""The steps of the approved scene that set the journey up and act on the page: seeds and changes with
counted stations and steps, a station with a long name, noting the scene as it stands, watching
the sun, its rays and its ring, scrolling, and moving the pointer around the window.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step measures, and the contract the design makes
testable to measure it, are `features/approved_scene.py`'s and `features/approved_scene_page.py`'s.
The words a step looks for are the names the scripted server gives. No step names a sentence of the
change's text.
"""

from __future__ import annotations

import time

from approved_scene_measures import (
    AMBIENT,
    LONG_NAME_WORDS,
    OBJECT_KINDS,
    clear_of_parts,
    plates,
    server,
    the_objects,
)
from approved_scene_page import objects_of, scene_objects, transforms_of, window_size
from behave import given, when
from behave.runner import Context
from journey_server_fixture import seed_path, station_path
from motion_context import page


# ---------------------------------------------------------------------------------------------
# Given


@given('the project "{project}" has a picked seed "{seed}" with {count:d} stations still ahead, named "{prefix} 1" onward')
def seed_with_counted_stations(context: Context, project: str, seed: str, count: int, prefix: str) -> None:
    scripted = server(context)
    journey = scripted.journey(project)
    journey["seed_picked"] = True
    journey["seed_path"] = seed_path(seed)
    names = [f"{prefix} {number}" for number in range(1, count + 1)]
    journey["stations"] = [{"name": name, "ticked": False, "path": station_path(name)} for name in names]
    scripted.save()
    context.seed_stations = names


@given('the scripted journey server reads the change "{change}" as running for "{project}", waiting on {count:d} steps named "{prefix} 1" onward')
def change_with_counted_steps(context: Context, change: str, project: str, count: int, prefix: str) -> None:
    steps = [{"step": f"{prefix} {n}", "run": f"{prefix.lower()}-{n}"} for n in range(1, count + 1)]
    server(context).set_change(project, status="running", change=change, steps=steps)


@given('the project "{project}" has an open station whose name is {count:d} characters long, with no reached-when')
def open_station_with_long_name(context: Context, project: str, count: int) -> None:
    words = []
    while len(" ".join(words)) < count:
        words.extend(LONG_NAME_WORDS.split())
    name = " ".join(words)[:count].rstrip()
    while len(name) < count:
        name += "s"
    scripted = server(context)
    scripted.journey(project)["open_stations"].append(
        {"name": name, "path": station_path("long-name"), "reached_when": None}
    )
    scripted.save()
    context.long_name = name


# ---------------------------------------------------------------------------------------------
# When


@when("the sun, its rays and its ring are noted as they stand")
def note_ambient(context: Context) -> None:
    for kind in AMBIENT:
        the_objects(context, kind)
    context.noted_ambient = transforms_of(page(context), AMBIENT)


@when("the sun, its rays and its ring are watched for {seconds:g} seconds")
def watch_ambient(context: Context, seconds: float) -> None:
    on = page(context)
    for kind in AMBIENT:
        the_objects(context, kind)
    looks = []
    started = time.monotonic()
    while True:
        now = time.monotonic() - started
        looks.append(
            {
                "t": now,
                "ambient": transforms_of(on, AMBIENT),
                "horizon": objects_of(scene_objects(on), "horizon")[0]["box"],
                "plates": {item["name"]: item["box"] for item in plates(context)},
            }
        )
        if now >= seconds:
            break
        time.sleep(0.08)
    context.ambient_looks = looks


@when("the scene's stones, gates and posts are noted where they stand")
def note_places(context: Context) -> None:
    time.sleep(2.0)
    found = scene_objects(page(context))
    context.noted_places = {
        (item["kind"], item["name"]): item["own"] for item in found if item["kind"] in OBJECT_KINDS
    }
    assert context.noted_places, "The scene draws no stone, gate or post to note."


@when("the page is scrolled to its end")
def scroll_to_end(context: Context) -> None:
    page(context).evaluate("() => window.scrollTo(0, document.documentElement.scrollHeight)")
    time.sleep(0.5)


@when("the page is scrolled to its top")
def scroll_to_top(context: Context) -> None:
    page(context).evaluate("() => window.scrollTo(0, 0)")
    time.sleep(0.5)


@when("the owner moves the pointer to each edge and each corner of the window in turn")
def pointer_everywhere(context: Context) -> None:
    on = page(context)
    size = window_size(on)
    wrong = clear_of_parts(context, "unturned")
    for fx, fy in ((0.5, 0.5), (0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0),
                   (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)):
        x = min(max(size["width"] * fx, 2), size["width"] - 2)
        y = min(max(size["height"] * fy, 2), size["height"] - 2)
        on.mouse.move(x, y, steps=6)
        time.sleep(0.6)
        wrong += clear_of_parts(context, f"pointer at ({x:.0f}, {y:.0f})")
    context.plates_over_parts = wrong
