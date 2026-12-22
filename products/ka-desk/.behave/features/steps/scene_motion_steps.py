"""The steps of the scenarios in which the scene behind the project view moves while motion runs:
clouds drift above the horizon, the water lines travel, a ball hops on a running step's stone,
lanterns swing at the open station's gate, and the scene turns toward the pointer while the parts
and the header stay where they are.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
What a step measures, and the contract the design makes testable to measure it, is
`features/motion_page.py`'s. No step names a sentence of the change's text.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from motion_context import (
    SCREEN_TIMEOUT_MS,
    NEW_THING_TIMEOUT_MS,
    SETTLE_SECONDS,
    page,
    window_size,
    part_boxes,
    part_places,
    header_control_boxes,
    boxes_differ,
    the_geometry,
    horizon_line,
    clouds_above_horizon,
    unturned,
)
from motion_page import (
    MAX_TURN_DEGREES,
    STILL_PX,
    TURNED_DEGREES,
    moved_objects,
    objects_of,
    scene_facings,
    scene_geometry,
    turn_from,
    wait_until,
    watch_scene,
)


@when("the screen is noted as it stands")
def note_screen(context: Context) -> None:
    on = page(context)
    time.sleep(SETTLE_SECONDS)
    wait_until(
        lambda: scene_geometry(on) is not None,
        SCREEN_TIMEOUT_MS,
        lambda: "No scene is drawn.",
    )
    context.noted_geometry = the_geometry(on)
    context.noted_facings = scene_facings(on)
    context.noted_part_boxes = part_boxes(on)
    context.noted_part_places = part_places(on)
    context.noted_header_controls = header_control_boxes(on)


@when("the scene is watched for {seconds:g} seconds, with the pointer still")
def watch(context: Context, seconds: float) -> None:
    context.scene_looks = watch_scene(page(context), seconds)


@when("the owner moves the pointer to the window's {side} edge, half way down")
def pointer_to_edge(context: Context, side: str) -> None:
    assert side in ("left", "right"), side
    on = page(context)
    size = window_size(on)
    x = 4 if side == "left" else size["width"] - 4
    on.mouse.move(x, size["height"] / 2, steps=8)


@when("the pointer leaves the window")
def pointer_leaves(context: Context) -> None:
    on = page(context)
    size = window_size(on)
    on.mouse.move(-20, size["height"] / 2, steps=2)
    # What the browser tells a page when the pointer crosses out of its window.
    on.evaluate(
        """() => {
            const root = document.documentElement;
            const options = {bubbles: false, relatedTarget: null, clientX: -20, clientY: innerHeight / 2};
            root.dispatchEvent(new PointerEvent('pointerout', {...options, bubbles: true}));
            root.dispatchEvent(new PointerEvent('pointerleave', options));
            root.dispatchEvent(new MouseEvent('mouseout', {...options, bubbles: true}));
            root.dispatchEvent(new MouseEvent('mouseleave', options));
            document.dispatchEvent(new MouseEvent('mouseleave', options));
        }"""
    )


@then("the scene draws at least one cloud, and every cloud lies wholly above the horizon")
def clouds_drawn(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: bool(objects_of(scene_geometry(on), "cloud")),
        NEW_THING_TIMEOUT_MS,
        lambda: "The scene draws no cloud.",
    )
    wrong = clouds_above_horizon(the_geometry(on))
    assert not wrong, f"Not every cloud lies wholly above the horizon: {wrong}"


@then('the scene draws lanterns at the gate "{gate}", and at no other place')
def lanterns_at_gate(context: Context, gate: str) -> None:
    on = page(context)
    wait_until(
        lambda: bool(objects_of(scene_geometry(on), "mark", "lantern")),
        NEW_THING_TIMEOUT_MS,
        lambda: "The scene draws no lantern.",
    )
    geometry = the_geometry(on)
    gates = [item for item in objects_of(geometry, "gate") if item["name"] == gate]
    assert gates, f"The scene draws no gate for {gate!r}."
    box = gates[0]["box"]
    width = box["right"] - box["left"]
    for lantern in objects_of(geometry, "mark", "lantern"):
        assert lantern["name"] == gate, f"A lantern hangs for {lantern['name']!r}, not for {gate!r}."
        middle = (lantern["box"]["left"] + lantern["box"]["right"]) / 2
        assert box["left"] - width / 2 <= middle <= box["right"] + width / 2, (
            f"A lantern for {gate!r} stands at {middle:.1f}, away from its gate at "
            f"{box['left']:.1f} to {box['right']:.1f}."
        )


@then('the scene draws a ball on the stone of "{first}" or of "{second}", and on no other stone')
def ball_on_running_stone(context: Context, first: str, second: str) -> None:
    on = page(context)
    wait_until(
        lambda: bool(objects_of(scene_geometry(on), "mark", "ball")),
        NEW_THING_TIMEOUT_MS,
        lambda: "The scene draws no ball.",
    )
    geometry = the_geometry(on)
    stones = {item["name"]: item["box"] for item in objects_of(geometry, "stone")}
    for ball in objects_of(geometry, "mark", "ball"):
        assert ball["name"] in (first, second), f"A ball stands for {ball['name']!r}."
        stone = stones.get(ball["name"])
        assert stone is not None, f"A ball stands for {ball['name']!r}, whose stone is not drawn."
        middle = (ball["box"]["left"] + ball["box"]["right"]) / 2
        assert stone["left"] <= middle <= stone["right"], (
            f"The ball for {ball['name']!r} stands at {middle:.1f}, off its stone at "
            f"{stone['left']:.1f} to {stone['right']:.1f}."
        )


@then("the scene draws no lantern and no ball")
def no_lantern_no_ball(context: Context) -> None:
    geometry = the_geometry(page(context))
    found = [item["mark"] for item in objects_of(geometry, "mark")]
    assert not found, f"The scene draws marks: {found}"


@then("a cloud drifted sideways while it was watched")
def cloud_drifted(context: Context) -> None:
    looks = context.scene_looks
    drift = 0.0
    for index in range(len(objects_of(looks[0], "cloud"))):
        lefts = [
            objects_of(look, "cloud")[index]["box"]["left"]
            for look in looks
            if len(objects_of(look, "cloud")) > index
        ]
        drift = max(drift, max(lefts) - min(lefts))
    assert drift >= 1.0, f"No cloud drifted sideways: the furthest any moved was {drift:.2f} CSS pixels."


@then("every cloud lay wholly above the horizon at every look")
def clouds_stayed_above(context: Context) -> None:
    for look in context.scene_looks:
        wrong = clouds_above_horizon(look)
        assert not wrong, f"A cloud left the sky: {wrong}"


@then("every ball hopped while it was watched")
def balls_hopped(context: Context) -> None:
    looks = context.scene_looks
    balls = objects_of(looks[0], "mark", "ball")
    assert balls, "The scene draws no ball."
    for index, ball in enumerate(balls):
        tops = [
            objects_of(look, "mark", "ball")[index]["box"]["top"]
            for look in looks
            if len(objects_of(look, "mark", "ball")) > index
        ]
        assert max(tops) - min(tops) >= 4, (
            f"The ball for {ball['name']!r} did not hop: its top moved by {max(tops) - min(tops):.2f} CSS pixels."
        )


@then("every lantern swung while it was watched")
def lanterns_swung(context: Context) -> None:
    looks = context.scene_looks
    lanterns = objects_of(looks[0], "mark", "lantern")
    assert lanterns, "The scene draws no lantern."
    for index, lantern in enumerate(lanterns):
        seen = [
            objects_of(look, "mark", "lantern")[index]
            for look in looks
            if len(objects_of(look, "mark", "lantern")) > index
        ]
        swung = any(
            any(abs(a["box"][e] - b["box"][e]) >= STILL_PX for e in ("left", "top", "right", "bottom"))
            or a["transforms"] != b["transforms"]
            for a, b in zip(seen, seen[1:])
        )
        assert swung, f"The lantern for {lantern['name']!r} did not swing."


@then("within {seconds:g} seconds, what the scene shows of the water below the horizon changes")
def water_lines_travel(context: Context, seconds: float) -> None:
    on = page(context)
    geometry = the_geometry(on)
    scene_top = on.evaluate("() => document.querySelector('[data-scene]').getBoundingClientRect().top")
    size = window_size(on)
    top = scene_top + horizon_line(geometry) + 12
    clip = {"x": 0, "y": top, "width": size["width"], "height": size["height"] - top}
    assert clip["height"] > 20, f"No water lies below the horizon: the horizon is at {top:.1f}."
    first = on.screenshot(clip=clip, animations="allow")
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        time.sleep(0.25)
        if on.screenshot(clip=clip, animations="allow") != first:
            return
    raise AssertionError(f"For {seconds} seconds, nothing the scene shows below the horizon changed.")


@then("the scene moved while it was watched")
def scene_moved(context: Context) -> None:
    looks = context.scene_looks
    moved = set()
    for look in looks[1:]:
        moved.update(moved_objects(looks[0], look))
    assert moved, "Nothing in the scene moved while it was watched."


@then("the scene is turned toward the pointer, by no more than 7 degrees on either axis")
def scene_turned(context: Context) -> None:
    context.turn_sign = check_turned(context, None)


@then("the scene is turned the other way, by no more than 7 degrees on either axis")
def scene_turned_other_way(context: Context) -> None:
    sign = getattr(context, "turn_sign", None)
    assert sign is not None, "The scene was not seen turned one way first."
    context.turn_sign = check_turned(context, -sign)


def check_turned(context: Context, sign: int | None) -> int:
    on = page(context)
    rest = context.noted_facings

    def turned() -> bool:
        turns = turn_from(rest, scene_facings(on))
        return any(abs(y) >= TURNED_DEGREES for y, _x in turns.values()) and (
            sign is None or any(y * sign >= TURNED_DEGREES for y, _x in turns.values())
        )

    wait_until(
        turned,
        1_500,
        lambda: f"The scene is not turned {'toward the pointer' if sign is None else 'the other way'}: "
        f"{turn_from(rest, scene_facings(on))} degrees.",
    )
    for _ in range(6):
        for kind, (about_y, about_x) in turn_from(rest, scene_facings(on)).items():
            assert abs(about_y) <= MAX_TURN_DEGREES and abs(about_x) <= MAX_TURN_DEGREES, (
                f"The {kind} is turned {about_y:.2f} and {about_x:.2f} degrees, past 7 degrees."
            )
        time.sleep(0.1)
    turns = turn_from(rest, scene_facings(on))
    largest = max(turns.values(), key=lambda pair: abs(pair[0]))[0]
    return 1 if largest > 0 else -1


@then("no part and no header control has moved since they were noted")
def parts_and_header_still(context: Context) -> None:
    on = page(context)
    now = part_boxes(on)
    moved = [
        name
        for name, box in context.noted_part_boxes.items()
        if name not in now or boxes_differ(box, now[name])
    ]
    assert not moved, f"These parts moved: {moved}, from {context.noted_part_boxes} to {now}."
    controls = header_control_boxes(on)
    assert len(controls) == len(context.noted_header_controls), (
        f"The header holds {len(controls)} controls, not the {len(context.noted_header_controls)} it held."
    )
    shifted = [
        (before, after)
        for before, after in zip(context.noted_header_controls, controls)
        if boxes_differ(before, after)
    ]
    assert not shifted, f"Header controls moved: {shifted}"


@then("within 1 second the scene is back in its unturned pose")
def back_unturned(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: not unturned(context.noted_facings, scene_facings(on)),
        1_000,
        lambda: f"The scene is still turned: {unturned(context.noted_facings, scene_facings(on))}",
    )
