"""The steps of the approved scene that look at the sun, its rays and its ring: where they stand, how they
look, what lies in front of them, and how they move and come to rest.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step measures, and the contract the design makes
testable to measure it, are `features/approved_scene.py`'s and `features/approved_scene_page.py`'s.
The words a step looks for are the names the scripted server gives. No step names a sentence of the
change's text.
"""

from __future__ import annotations

import math

from approved_scene import FINISH, RAYS_OVER_SKY, SKY, luminance, near, wait_until
from approved_scene_measures import (
    AMBIENT,
    RATE_TOLERANCE,
    RAYS_TURN_SECONDS,
    RING_TURN_SECONDS,
    SWELL_TOP,
    centre,
    march,
    outlined,
    sun_disc,
    sun_in_front,
    the_objects,
    water_covers_sun,
)
from approved_scene_page import (
    front_kind,
    hit_stacks,
    horizon_y,
    run_js,
    scene_box,
    scene_objects,
    scene_shot,
    transforms_of,
    window_size,
)
from behave import then
from behave.runner import Context
from motion_context import AT_ONCE_MS, page


# ---------------------------------------------------------------------------------------------
# Then — the sun, its rays and its ring


@then("the scene draws a sun, its rays and its ring")
def ambient_drawn(context: Context) -> None:
    for kind in AMBIENT:
        the_objects(context, kind)


@then("the scene draws a sun, centred left to right, its centre on the horizon line, with only its upper half showing above the water")
def sun_on_horizon(context: Context) -> None:
    on = page(context)
    cx, cy, radius = sun_disc(context)
    scene = scene_box(on)
    horizon = horizon_y(on)
    middle = (scene["left"] + scene["right"]) / 2
    assert abs(cx - middle) <= max(2.0, scene["width"] * 0.005), (
        f"The sun's centre is at {cx:.1f}, not centred in the scene at {middle:.1f}."
    )
    assert abs(cy - horizon) <= 3, f"The sun's centre is at {cy:.1f}, not on the horizon line at {horizon:.1f}."
    above = [(cx, horizon - radius * 0.5), (cx - radius * 0.4, horizon - radius * 0.3)]
    below = [(cx, horizon + radius * 0.5), (cx - radius * 0.4, horizon + radius * 0.3),
             (cx + radius * 0.4, horizon + radius * 0.3)]
    stacks = hit_stacks(on, above + below)
    for point, stack in zip(above, stacks[: len(above)]):
        assert sun_in_front(stack), f"Above the horizon at {point}, the sun is not drawn in front: {stack[:4]}."
    for point, stack in zip(below, stacks[len(above):]):
        assert water_covers_sun(stack), f"Below the horizon at {point}, the water does not cover the sun: {stack[:4]}."


@then("the sun is filled yellow with an ink outline, and carries no word")
def sun_look(context: Context) -> None:
    on = page(context)
    cx, cy, radius = sun_disc(context)
    shot = scene_shot(on, ("stone", "gate", "post", "mark", "plate"))
    inside = shot.at(cx, cy - radius * 0.5)
    assert inside is not None and near(inside, FINISH, 16), f"The sun is filled {inside}, not {FINISH}."
    column = march(shot, (cx, cy - radius * 0.5), (0, -1), radius * 0.5 + 8)
    assert outlined(column, lambda p: near(p, FINISH, 30), dark=0.06), (
        "The sun's disc has no ink outline above it: from inside the disc upward the pixels are "
        f"{column[-12:]}."
    )
    words = run_js(on, "const s = objectsOf('sun')[0]; return (s.innerText || s.textContent || '').trim();")
    assert words == "", f"The sun carries the words {words!r}."


@then("the scene shows no word of a finish line")
def no_finish_words(context: Context) -> None:
    words = run_js(page(context), "const s = sceneEl(); return s ? (s.innerText || s.textContent || '') : '';")
    assert "finish" not in str(words).lower(), f"The scene shows words of a finish line: {words!r}."


@then("the scene draws rays from the sun that reach the scene's left, right and top edges above the horizon, and show nowhere below it")
def rays_reach(context: Context) -> None:
    on = page(context)
    the_objects(context, "rays")
    scene = scene_box(on)
    horizon = horizon_y(on)
    size = window_size(on)
    top = scene["top"] + 1
    edges = [(scene["left"] + 1, y) for y in (top + 2, (top + horizon) / 2, horizon - 4)]
    edges += [(scene["right"] - 2, y) for y in (top + 2, (top + horizon) / 2, horizon - 4)]
    edges += [(scene["left"] + scene["width"] * f, top) for f in (0.02, 0.25, 0.5, 0.75, 0.98)]
    bottom = min(scene["bottom"], size["height"]) - 2
    under = [
        (scene["left"] + scene["width"] * f, y)
        for f in (0.02, 0.2, 0.4, 0.5, 0.6, 0.8, 0.98)
        for y in (horizon + 6, (horizon + bottom) / 2, bottom)
    ]
    stacks = hit_stacks(on, edges + under)
    missing = [p for p, s in zip(edges, stacks[: len(edges)]) if not any(e["kind"] == "rays" for e in s)]
    assert not missing, f"The rays do not reach these points of the scene's edges above the horizon: {missing}"
    showing = [p for p, s in zip(under, stacks[len(edges):]) if front_kind(s) == "rays"]
    assert not showing, f"The rays show below the horizon at {showing}"


@then("the rays are hard-edged, their one colour alternating with empty sky")
def rays_alternate(context: Context) -> None:
    on = page(context)
    scene = scene_box(on)
    clip = {"x": scene["left"], "y": scene["top"], "width": scene["width"], "height": 12}
    shot = scene_shot(on, ("stone", "gate", "post", "mark", "plate"), clip)
    best = (0, 1.0, "")
    for row in (3, 6, 9):
        classes = []
        other = 0
        for x in range(int(scene["width"])):
            pixel = shot.at(scene["left"] + x, scene["top"] + row)
            if pixel is None:
                continue
            if near(pixel, RAYS_OVER_SKY, 20):
                classes.append("ray")
            elif near(pixel, SKY, 10):
                classes.append("sky")
            else:
                other += 1
        switches = sum(1 for a, b in zip(classes, classes[1:]) if a != b)
        share = other / max(1, other + len(classes))
        if switches > best[0]:
            best = (switches, share, f"row {row}: {classes.count('ray')} ray pixels, {classes.count('sky')} sky")
    assert best[0] >= 6, (
        f"Along the top of the scene the rays' colour {RAYS_OVER_SKY} does not alternate with the "
        f"sky {SKY}: at best {best[0]} changes ({best[2]})."
    )
    assert best[1] <= 0.15, (
        f"Along the top of the scene {best[1]:.0%} of the pixels are neither the rays' colour nor the "
        "sky: the rays are not hard-edged."
    )


@then("the scene draws a dashed ink ring around the sun, centred on it and larger than it")
def ring_drawn(context: Context) -> None:
    on = page(context)
    cx, cy, radius = sun_disc(context)
    ring = the_objects(context, "ring")[0]["box"]
    rx = (ring["left"] + ring["right"]) / 2
    ry = ring["top"] + ring["width"] / 2
    assert abs(rx - cx) <= 3 and abs(ry - cy) <= 3, (
        f"The ring is centred at ({rx:.1f}, {ry:.1f}), not on the sun's centre ({cx:.1f}, {cy:.1f})."
    )
    outer = ring["width"] / 2
    assert outer > radius + 2, f"The ring's radius {outer:.1f} is not larger than the sun's {radius:.1f}."
    shot = scene_shot(on, ("stone", "gate", "post", "mark", "plate"))
    marks = []
    for degrees in range(12, 169, 2):
        a = math.radians(degrees)
        darkest = min(
            (luminance(p), p)
            for k in (1, 2, 3, 4, 5)
            if (p := shot.at(cx + (outer - k) * math.cos(a), cy - (outer - k) * math.sin(a))) is not None
        )
        marks.append(darkest[0] < 0.05)
    switches = sum(1 for a, b in zip(marks, marks[1:]) if a != b)
    share = sum(marks) / len(marks)
    assert switches >= 8 and 0.15 <= share <= 0.9, (
        f"The ring is not a dashed ink circle: along its upper half {share:.0%} of the samples are ink, "
        f"with {switches} changes between ink and no ink."
    )
    context.ring_circle = (cx, cy, outer)


@then("the rays lie behind the ring, the ring behind the sun, and every stone, gate, post, ball, lantern and plate in front of all three")
def ambient_depth(context: Context) -> None:
    on = page(context)
    cx, cy, radius = sun_disc(context)
    ring = the_objects(context, "ring")[0]["box"]
    outer = ring["width"] / 2
    circle = [
        (cx + (outer - k) * math.cos(math.radians(d)), cy - (outer - k) * math.sin(math.radians(d)))
        for d in range(12, 169, 3)
        for k in (1, 2, 3)
    ]
    inside = [(cx, cy - radius * 0.5), (cx - radius * 0.3, cy - radius * 0.4)]
    stacks = hit_stacks(on, inside + circle)
    for point, stack in zip(inside, stacks[: len(inside)]):
        assert sun_in_front(stack), f"At {point} inside the sun, {stack[:3]} is in front of it."
    ring_fronts = [next((e["kind"] for e in st if e["kind"] in ("ring", "rays")), None) for st in stacks[len(inside):]]
    assert "ring" in ring_fronts, (
        f"Nowhere on its circle is the ring in front of the rays: the front objects there are {set(ring_fronts)}."
    )
    found = scene_objects(on)
    wrong = []
    for item in found:
        if item["kind"] not in ("stone", "gate", "post", "mark", "plate"):
            continue
        box = item["own"] if item["own"]["width"] > 0 else item["box"]
        point = centre(box)
        stack = hit_stacks(on, [point])[0]
        order = [(e["kind"], e["name"]) for e in stack]
        mine = next((i for i, e in enumerate(stack) if e["kind"] == item["kind"] and e["name"] == item["name"]), None)
        behind = next((i for i, e in enumerate(stack) if e["kind"] in AMBIENT), None)
        if mine is None or (behind is not None and behind < mine):
            wrong.append(f"the {item['kind']} {item['mark'] or ''} {item['name']!r} at {point}: {order[:5]}")
    assert not wrong, f"These objects are not drawn in front of the sun, its rays and its ring: {wrong}"


@then("the sun swells from scale 1 to 1.035 and back, the rays turn once every 140 seconds and the ring once every 90 seconds, about the sun's centre")
def ambient_moves(context: Context) -> None:
    looks = context.ambient_looks
    span = looks[-1]["t"] - looks[0]["t"]
    sun = looks[0]["ambient"]["sun"]
    scales = [[look["ambient"]["sun"][i]["scale"] for look in looks] for i in range(len(sun))]
    swell = max(scales, key=lambda series: max(series) - min(series))
    assert max(swell) <= SWELL_TOP + 0.002 and min(swell) >= 0.998, (
        f"The sun's scale ran from {min(swell):.4f} to {max(swell):.4f}, outside 1 to {SWELL_TOP}."
    )
    assert max(swell) - min(swell) >= 0.028, (
        f"The sun did not swell from 1 to {SWELL_TOP} in {span:.1f} seconds: its scale ran from "
        f"{min(swell):.4f} to {max(swell):.4f}."
    )
    for kind, seconds in (("rays", RAYS_TURN_SECONDS), ("ring", RING_TURN_SECONDS)):
        elements = looks[0]["ambient"][kind]
        rates = []
        for index in range(len(elements)):
            turns = [look["ambient"][kind][index]["turn"] for look in looks]
            unwrapped = [turns[0]]
            for value in turns[1:]:
                step = (value - unwrapped[-1] + 180) % 360 - 180
                unwrapped.append(unwrapped[-1] + step)
            rates.append(abs(unwrapped[-1] - unwrapped[0]) / span)
        rate = max(rates)
        wanted = 360 / seconds
        assert abs(rate - wanted) <= wanted * RATE_TOLERANCE, (
            f"The {kind} turn at {rate:.3f} degrees a second, not one turn every {seconds:g} seconds "
            f"({wanted:.3f} degrees a second)."
        )


@then("no colour and no opacity of the sun, its rays or its ring changed while they were watched")
def ambient_colours_steady(context: Context) -> None:
    looks = context.ambient_looks
    for kind in AMBIENT:
        first = [element["look"] for element in looks[0]["ambient"][kind]]
        for look in looks[1:]:
            now = [element["look"] for element in look["ambient"][kind]]
            assert now == first, f"A colour or an opacity of the {kind} changed: from {first} to {now}."


@then("the horizon line and every plate stood still while they were watched")
def horizon_and_plates_still(context: Context) -> None:
    looks = context.ambient_looks
    for look in looks[1:]:
        for edge in ("left", "top", "right", "bottom"):
            assert abs(look["horizon"][edge] - looks[0]["horizon"][edge]) <= 0.5, (
                f"The horizon line moved: from {looks[0]['horizon']} to {look['horizon']}."
            )
        for name, box in look["plates"].items():
            before = looks[0]["plates"].get(name)
            assert before is not None and all(abs(box[e] - before[e]) <= 0.5 for e in ("left", "top", "right", "bottom")), (
                f"The plate of {name!r} moved: from {before} to {box}."
            )


def ambient_off_rest(noted: dict, now: dict) -> list[str]:
    wrong = []
    for kind in AMBIENT:
        if kind not in now or len(now[kind]) != len(noted.get(kind, [])):
            wrong.append(f"the {kind} is not drawn as it was noted")
            continue
        for index, (a, b) in enumerate(zip(noted[kind], now[kind])):
            turn = abs((b["turn"] - a["turn"] + 180) % 360 - 180)
            if turn > 0.3 or abs(b["scale"] - a["scale"]) > 0.002:
                wrong.append(f"the {kind}'s element {index} is turned {turn:.2f} degrees and scaled {b['scale']:.4f}, not {a['scale']:.4f}")
    return wrong


@then("at once, the sun, its rays and its ring stand exactly as they were noted")
def ambient_at_rest_at_once(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: not ambient_off_rest(context.noted_ambient, transforms_of(on, AMBIENT)),
        AT_ONCE_MS,
        lambda: f"The sun, its rays and its ring are not at rest: {ambient_off_rest(context.noted_ambient, transforms_of(on, AMBIENT))}",
    )


@then("within {seconds:g} seconds, with no input, the sun, its rays and its ring stand exactly as they were noted")
def ambient_at_rest_within(context: Context, seconds: float) -> None:
    on = page(context)
    wait_until(
        lambda: not ambient_off_rest(context.noted_ambient, transforms_of(on, AMBIENT)),
        int(seconds * 1000),
        lambda: f"The sun, its rays and its ring are not at rest: {ambient_off_rest(context.noted_ambient, transforms_of(on, AMBIENT))}",
    )


@then("within {seconds:g} seconds, with no input, the sun swells and the rays and the ring turn")
def ambient_moving(context: Context, seconds: float) -> None:
    on = page(context)
    first = transforms_of(on, AMBIENT)
    for kind in AMBIENT:
        assert kind in first, f"The scene draws no {kind}."

    def moved() -> list[str]:
        now = transforms_of(on, AMBIENT)
        still = []
        for kind in AMBIENT:
            changed = any(
                abs((b["turn"] - a["turn"] + 180) % 360 - 180) > 0.05 or abs(b["scale"] - a["scale"]) > 0.0005
                for a, b in zip(first[kind], now.get(kind, []))
            )
            if not changed:
                still.append(kind)
        return still

    wait_until(lambda: not moved(), int(seconds * 1000), lambda: f"These did not move: {moved()}")
