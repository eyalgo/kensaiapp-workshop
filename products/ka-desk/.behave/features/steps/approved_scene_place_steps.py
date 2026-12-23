"""The steps of the approved scene that look at where each object stands and at the water: places kept,
the order and the reference's places, the nearest stones clear, and the water lines' weight,
travel and reach.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step measures, and the contract the design makes
testable to measure it, are `features/approved_scene.py`'s and `features/approved_scene_page.py`'s.
The words a step looks for are the names the scripted server gives. No step names a sentence of the
change's text.
"""

from __future__ import annotations

import json
import re
import time

from approved_scene import (
    REFERENCE_GATE,
    REFERENCE_PLANE,
    REFERENCE_POSTS,
    REFERENCE_STONES,
    WATER,
    wait_until,
)
from approved_scene_measures import (
    LINE_SPACING,
    LINE_TRAVEL_SECONDS,
    LINE_WIDTH,
    OBJECT_KINDS,
    PLACE_TOLERANCE,
    overlaps,
    part_and_header_boxes,
    the_objects,
)
from approved_scene_page import (
    flatten,
    front_kind,
    hit_stacks,
    horizon_y,
    objects_of,
    plane_places,
    run_js,
    scene_objects,
    scene_shot,
    unflatten,
    window_size,
)
from behave import then
from behave.runner import Context
from motion_context import SCREEN_TIMEOUT_MS, page


# ---------------------------------------------------------------------------------------------
# Then — where each object stands


@then("every stone, gate and post noted that the scene still draws stands where it stood, within 1 CSS pixel")
def places_kept(context: Context) -> None:
    time.sleep(1.0)
    now = {(item["kind"], item["name"]): item["own"] for item in scene_objects(page(context)) if item["kind"] in OBJECT_KINDS}
    compared, moved = 0, []
    for key, before in context.noted_places.items():
        if key not in now:
            continue
        compared += 1
        after = now[key]
        shift = max(abs(after[e] - before[e]) for e in ("left", "top", "right", "bottom"))
        if shift > 1:
            moved.append(f"the {key[0]} {key[1]!r} moved {shift:.1f} CSS pixels")
    assert compared, "No object noted is still drawn."
    assert not moved, f"Objects moved when another appeared or went: {moved}"


@then('the scene draws the {count:d} posts "{prefix} 1" onward, each strictly farther than the one before it, its bottom edge strictly higher')
def counted_posts_rise(context: Context, count: int, prefix: str) -> None:
    on = page(context)
    names = [f"{prefix} {n}" for n in range(1, count + 1)]

    def drawn() -> dict[str, dict]:
        return {item["name"]: item["bare"] for item in objects_of(scene_objects(on), "post")}

    wait_until(
        lambda: sorted(drawn()) == sorted(names),
        SCREEN_TIMEOUT_MS,
        lambda: f"The scene draws {len(drawn())} posts, not the {count} named {prefix!r} 1 onward.",
    )
    boxes = drawn()
    bottoms = [boxes[name]["bottom"] for name in names]
    wrong = [f"{names[i + 1]!r} at {b:.2f} is not higher than {names[i]!r} at {a:.2f}"
             for i, (a, b) in enumerate(zip(bottoms, bottoms[1:])) if not b < a]
    assert not wrong, f"The posts do not rise strictly from near to far: {wrong[:6]}"


@then("every stone stands nearer than every gate, and every object's foot lies on the water below the horizon")
def order_and_feet(context: Context) -> None:
    on = page(context)
    found = scene_objects(on)
    horizon = horizon_y(on)
    stones = objects_of(found, "stone")
    gates = objects_of(found, "gate")
    if stones and gates:
        assert min(s["bare"]["bottom"] for s in stones) > max(g["bare"]["bottom"] for g in gates), (
            "A stone does not stand nearer than every gate."
        )
    high = [f"the {item['kind']} {item['name']!r} at {item['bare']['bottom']:.1f}" for item in found
            if item["kind"] in OBJECT_KINDS and not item["bare"]["bottom"] > horizon]
    assert not high, f"These objects' feet do not lie below the horizon at {horizon:.1f}: {high[:6]}"


@then('the first {stones:d} stones, the gate and the first {posts:d} posts stand on the water plane within 3% of its width and depth of the reference\'s places, after one shift shared by all')
def reference_places(context: Context, stones: int, posts: int) -> None:
    on = page(context)
    the_objects(context, "stone", stones)
    the_objects(context, "post", posts)
    found = plane_places(on)
    assert not found["problems"], f"The objects do not stand on one water plane: {found['problems']}"
    places = found["places"]
    # The view gives the stones and the posts in the server's order, which their numbers keep.
    stone_places = places["stone"]
    named = {entry["name"]: entry for entry in stone_places}
    stone_names = sorted(named, key=lambda n: int(n.rsplit(" ", 1)[-1]) if n.rsplit(" ", 1)[-1].isdigit() else 0)
    post_named = {entry["name"]: entry for entry in places["post"]}
    post_names = sorted(post_named, key=lambda n: int(n.rsplit(" ", 1)[-1]) if n.rsplit(" ", 1)[-1].isdigit() else 0)
    assert len(stone_names) >= stones and len(post_names) >= posts and places["gate"], (
        f"The plane holds {len(stone_names)} stones, {len(places['gate'])} gates and {len(post_names)} posts."
    )
    pairs = [(named[n], REFERENCE_STONES[i], f"stone {n!r}") for i, n in enumerate(stone_names[:stones])]
    pairs.append((places["gate"][0], REFERENCE_GATE, f"gate {places['gate'][0]['name']!r}"))
    pairs += [(post_named[n], REFERENCE_POSTS[i], f"post {n!r}") for i, n in enumerate(post_names[:posts])]
    dx = [entry["x"] - ref[0] / REFERENCE_PLANE[0] for entry, ref, _ in pairs]
    dy = [entry["y"] - ref[1] / REFERENCE_PLANE[1] for entry, ref, _ in pairs]
    sx, sy = (max(dx) + min(dx)) / 2, (max(dy) + min(dy)) / 2
    wrong = [
        f"the {label} stands {abs(ex - sx):.3f} of the width and {abs(ey - sy):.3f} of the depth off"
        for (entry, ref, label), ex, ey in zip(pairs, dx, dy)
        if abs(ex - sx) > PLACE_TOLERANCE or abs(ey - sy) > PLACE_TOLERANCE
    ]
    assert not wrong, (
        f"The objects do not follow the reference's winding line, after the shift ({sx:.3f}, {sy:.3f}): {wrong}"
    )


@then('the stones of "{first}" and "{second}" and every ball on them, through its whole hop, lie wholly inside the window and clear of every part of the project view and of the header')
def nearest_stones_clear(context: Context, first: str, second: str) -> None:
    on = page(context)
    the_objects(context, "stone", 2)
    size = window_size(on)
    seen: dict[str, dict] = {}
    started = time.monotonic()
    while time.monotonic() - started < 1.4:
        for item in scene_objects(on):
            if not ((item["kind"] == "stone" and item["name"] in (first, second))
                    or (item["kind"] == "mark" and item["mark"] == "ball" and item["name"] in (first, second))):
                continue
            key = f"{item['kind']} {item['mark'] or ''} {item['name']}"
            box = item["own"] if item["kind"] == "stone" else item["box"]
            if key in seen:
                old = seen[key]
                box = {"left": min(old["left"], box["left"]), "top": min(old["top"], box["top"]),
                       "right": max(old["right"], box["right"]), "bottom": max(old["bottom"], box["bottom"])}
            seen[key] = box
        time.sleep(0.04)
    assert any(k.startswith("mark ball") for k in seen), "The scene draws no ball on those stones."
    wrong = []
    for key, box in seen.items():
        if box["left"] < 0 or box["top"] < 0 or box["right"] > size["width"] or box["bottom"] > size["height"]:
            wrong.append(f"the {key} at {box} is not wholly inside the window")
        for name, part in part_and_header_boxes(context):
            if overlaps(box, part):
                wrong.append(f"the {key} at {box} lies under {name}")
    assert not wrong, f"The nearest stones or their balls are hidden: {wrong}"


# ---------------------------------------------------------------------------------------------
# Then — the water


def line_centres(shot, x: float, top: int, bottom: int) -> tuple[list[float], list[int]]:
    """The centres and widths, at half their strength, of the water lines a column crosses."""
    strength = []
    for y in range(top, bottom):
        pixel = shot.at(x, y)
        strength.append(0.0 if pixel is None else sum(abs(a - b) for a, b in zip(pixel, WATER)))
    centres, widths = [], []
    y = 0
    while y < len(strength):
        window = strength[max(0, y - 46):y + 46]
        peak = max(window) if window else 0
        if peak >= 12 and strength[y] >= peak / 2:
            start = y
            while y < len(strength) and strength[y] >= peak / 2:
                y += 1
            if start > 0 and y < len(strength):
                centres.append(top + (start + y - 1) / 2)
                widths.append(y - start)
        y += 1
    return centres, widths


@then("on the water plane drawn untilted, the water lines are 2px strokes, one every 46px")
def water_lines_weight(context: Context) -> None:
    on = page(context)
    size = window_size(on)
    flattened = flatten(on)
    try:
        assert flattened, "No element of the scene is tilted 64 degrees: there is no water plane."
        hide = ("sky", "horizon", "sun", "rays", "ring", "stone", "gate", "post", "mark", "plate", "cloud", "path")
        horizon = horizon_y(on)
        x = size["width"] / 2
        clip = {"x": x - 1, "y": int(horizon) + 2, "width": 3, "height": size["height"] - int(horizon) - 3}
        shot = scene_shot(on, hide, clip)
        centres, widths = line_centres(shot, x, clip["y"], clip["y"] + clip["height"])
    finally:
        unflatten(on)
    assert len(centres) >= 4, f"The untilted water plane shows {len(centres)} water lines in the window's middle."
    gaps = sorted(b - a for a, b in zip(centres, centres[1:]))
    median_gap = gaps[len(gaps) // 2]
    median_width = sorted(widths)[len(widths) // 2]
    assert abs(median_width - LINE_WIDTH) <= 1, f"The water lines are {median_width}px strokes, not {LINE_WIDTH:g}px: {widths}."
    assert abs(median_gap - LINE_SPACING) <= 2, f"The water lines are {median_gap:g}px apart, not {LINE_SPACING:g}px: {gaps}."


@then("the water lines travel forward 46px every 9 seconds, linearly and without end")
def water_lines_travel_rate(context: Context) -> None:
    found = run_js(
        page(context),
        """
        const water = objectsOf('water')[0];
        if (!water) return null;
        return document.getAnimations().filter(a => a.effect && a.effect.target && water.contains(a.effect.target))
          .map(a => {
            const timing = a.effect.getComputedTiming();
            const frames = a.effect.getKeyframes();
            return {state: a.playState, duration: timing.duration, iterations: timing.iterations,
                    easing: timing.easing, frames: frames.map(f => JSON.stringify(f))};
          });
        """,
    )
    assert found, "No animation moves the water lines."

    def travel(frames: list[str]) -> float:
        first, last = json.loads(frames[0]), json.loads(frames[-1])
        best = 0.0
        for key in set(first) | set(last):
            if key in ("offset", "easing", "composite", "computedOffset"):
                continue
            a = [float(v) for v in re.findall(r"-?\d+(?:\.\d+)?(?=px)", str(first.get(key, "")))]
            b = [float(v) for v in re.findall(r"-?\d+(?:\.\d+)?(?=px)", str(last.get(key, "")))]
            if not b:
                continue
            a = a or [0.0] * len(b)
            best = max(best, max(abs(q - p) for p, q in zip(a, b)))
        return best

    matching = [
        a for a in found  # type: ignore[union-attr]
        if a["state"] == "running"
        and abs(float(a["duration"]) - LINE_TRAVEL_SECONDS * 1000) <= 100
        and (a["iterations"] is None or a["iterations"] == float("inf") or str(a["iterations"]) in ("Infinity", "inf"))
        and a["easing"] == "linear"
        and abs(travel(a["frames"]) - LINE_SPACING) <= 1
    ]
    assert matching, f"No running animation moves the water lines {LINE_SPACING:g}px every {LINE_TRAVEL_SECONDS:g}s, linearly and without end: {found}"


@then("below the horizon, the window's bottom edge and its right edge show water or what stands on it, at every point")
def water_to_edges(context: Context) -> None:
    on = page(context)
    size = window_size(on)
    horizon = horizon_y(on)
    points = [(x, size["height"] - 1) for x in range(1, size["width"], 48)]
    points.append((size["width"] - 1, size["height"] - 1))
    if horizon < size["height"] - 4:
        points += [(size["width"] - 1, y) for y in range(int(max(horizon, 0)) + 4, size["height"], 40)]
    stacks = hit_stacks(on, points)
    allowed = {"water", "stone", "gate", "post", "mark", "plate"}
    wrong = [f"({x:.0f}, {y:.0f}): {stack[:2] or 'no part of the scene'}" for (x, y), stack in zip(points, stacks)
             if front_kind(stack) not in allowed]
    assert not wrong, f"Below the horizon these points of the window's edges show no water: {wrong[:8]}"
