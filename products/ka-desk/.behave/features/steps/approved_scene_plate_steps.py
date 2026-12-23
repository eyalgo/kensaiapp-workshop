"""The steps of the approved scene that look at the ground and at the gates' plates: the bare water, no
cloud and no road, words only on plates, and each plate's words, look, place and typeface.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step measures, and the contract the design makes
testable to measure it, are `features/approved_scene.py`'s and `features/approved_scene_page.py`'s.
The words a step looks for are the names the scripted server gives. No step names a sentence of the
change's text.
"""

from __future__ import annotations

import time

from approved_scene import wait_until
from approved_scene_measures import centre, plate_of, plates
from approved_scene_page import front_kind, hit_stacks, objects_of, run_js, scene_objects
from behave import then
from behave.runner import Context
from motion_context import NEW_THING_TIMEOUT_MS, SCREEN_TIMEOUT_MS, page
from motion_page import objects_of as looked_objects


# ---------------------------------------------------------------------------------------------
# Then — what the scene draws, and what it does not


@then("the scene draws water, a sky and a horizon, with nothing on them: no sun, no rays, no ring, no road, no cloud, no stone, no gate, no post and no plate")
def bare_water(context: Context) -> None:
    on = page(context)

    def kinds() -> set[str]:
        return {item["kind"] for item in scene_objects(on)}

    wait_until(
        lambda: kinds() == {"water", "sky", "horizon"},
        SCREEN_TIMEOUT_MS,
        lambda: f"The scene draws {sorted(kinds())}, not water, a sky and a horizon alone.",
    )


@then("the scene draws no cloud")
def no_cloud(context: Context) -> None:
    found = objects_of(scene_objects(page(context)), "cloud")
    assert not found, f"The scene draws {len(found)} clouds."


@then("nothing in the scene drifted sideways while it was watched")
def nothing_drifted(context: Context) -> None:
    looks = context.scene_looks
    drifted = []
    for kind in ("sky", "cloud", "sun", "rays", "ring", "horizon"):
        for index in range(len(looked_objects(looks[0], kind))):
            lefts = [looked_objects(look, kind)[index]["box"]["left"] for look in looks
                     if len(looked_objects(look, kind)) > index]
            if max(lefts) - min(lefts) >= 1.0:
                drifted.append(f"the {kind} moved {max(lefts) - min(lefts):.1f} CSS pixels sideways")
    assert not drifted, f"Something in the scene drifted: {drifted}"


@then("the scene draws no road, and water shows at the foot of every gate and post it draws and between and around every stone")
def no_road(context: Context) -> None:
    on = page(context)
    found = scene_objects(on)
    roads = [item for item in found if item["kind"] in ("path", "road")]
    assert not roads, f"The scene draws a road: {roads}"
    points = []
    for item in found:
        if item["kind"] in ("gate", "post"):
            box = item["bare"]
            points.append((f"below the foot of the {item['kind']} {item['name']!r}", ((box["left"] + box["right"]) / 2, box["bottom"] + 4)))
        elif item["kind"] == "stone":
            box = item["own"]
            for label, x in (("left of", box["left"] - 6), ("right of", box["right"] + 6)):
                points.append((f"{label} the stone {item['name']!r}", (x, (box["top"] + box["bottom"]) / 2)))
    stones = sorted(objects_of(found, "stone"), key=lambda s: -s["own"]["bottom"])
    for near_stone, far_stone in zip(stones, stones[1:]):
        a, b = centre(near_stone["own"]), centre(far_stone["own"])
        if near_stone["own"]["top"] > far_stone["own"]["bottom"] + 2:
            mid = (near_stone["own"]["top"] + far_stone["own"]["bottom"]) / 2
            points.append((f"between the stones {near_stone['name']!r} and {far_stone['name']!r}", ((a[0] + b[0]) / 2, mid)))
    assert points, "The scene draws no stone, gate or post to look around."
    stacks = hit_stacks(on, [p for _label, p in points])
    # The water plane the objects stand in carries no `data-scene-object` and paints no ground of its
    # own (contract item 3; change_design.md § 3, Sub-job C item 5), so an element of no kind is
    # see-through here, and what shows in front is the first object of a kind.
    drawn = [[item for item in stack if item["kind"] != "none"] for stack in stacks]
    wrong = [f"{label}: {stack[:3]}" for (label, _p), stack in zip(points, drawn) if front_kind(stack) != "water"]
    assert not wrong, f"Water does not show at these places: {wrong}"


@then("no word of the scene lies outside a plate")
def words_on_plates_only(context: Context) -> None:
    loose = run_js(
        page(context),
        """
        const scene = sceneEl();
        const found = [];
        const walker = document.createTreeWalker(scene, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          if (!node.textContent.trim()) continue;
          const holder = node.parentElement;
          if (!holder || !holder.closest('[data-scene-object="plate"]')) found.push(node.textContent.trim().slice(0, 60));
        }
        return found;
        """,
    )
    assert not loose, f"The scene shows words outside a plate: {loose}"


# ---------------------------------------------------------------------------------------------
# Then — the gate, its plate, the post, the stones and the balls


@then('the gate "{gate}" carries one plate, which reads exactly "{text}"')
def gate_plate_reads(context: Context, gate: str, text: str) -> None:
    check_plate_reads(context, gate, text, NEW_THING_TIMEOUT_MS)


@then('within {seconds:g} seconds, the gate "{gate}" carries one plate, which reads exactly "{text}"')
def gate_plate_reads_within(context: Context, seconds: float, gate: str, text: str) -> None:
    left = max(1, int(seconds * 1000 - (time.monotonic() - context.changed_at) * 1000))
    check_plate_reads(context, gate, text, left)


def check_plate_reads(context: Context, gate: str, text: str, timeout_ms: int) -> None:
    on = page(context)

    def wrong() -> str | None:
        found = [item for item in plates(context) if item["name"] == gate]
        gates = [item for item in objects_of(scene_objects(on), "gate") if item["name"] == gate]
        if len(gates) != 1:
            return f"The scene draws {len(gates)} gates for {gate!r}."
        if len(found) != 1:
            return f"The gate {gate!r} carries {len(found)} plates."
        if found[0]["text"] != " ".join(text.split()):
            return f"The plate of {gate!r} reads {found[0]['text']!r}, not {text!r}."
        return None

    wait_until(lambda: wrong() is None, timeout_ms, lambda: wrong() or "")


@then('the plate of the gate "{gate}" is an opaque paper plate with ink text, a 2px ink outline, a hard 4px ink shadow, the label corner and the Space Grotesk stack')
def plate_look(context: Context, gate: str) -> None:
    plate_of(context, gate)
    look = run_js(
        page(context),
        """
        const el = objectsOf('plate').find(p => p.getAttribute('data-scene-for') === argument);
        const s = getComputedStyle(el);
        return {background: s.backgroundColor, color: s.color, shadow: s.boxShadow, family: s.fontFamily,
                widths: [s.borderTopWidth, s.borderRightWidth, s.borderBottomWidth, s.borderLeftWidth],
                colours: [s.borderTopColor, s.borderRightColor, s.borderBottomColor, s.borderLeftColor],
                styles: [s.borderTopStyle, s.borderRightStyle, s.borderBottomStyle, s.borderLeftStyle],
                radii: [s.borderTopLeftRadius, s.borderTopRightRadius, s.borderBottomRightRadius, s.borderBottomLeftRadius]};
        """,
        gate,
    )
    ink = "rgb(21, 23, 26)"
    wrong = []
    if look["background"] != "rgb(251, 251, 246)":
        wrong.append(f"its ground is {look['background']}, not an opaque paper ground")
    if look["color"] != ink:
        wrong.append(f"its text is {look['color']}, not ink")
    if look["widths"] != ["2px"] * 4 or look["colours"] != [ink] * 4 or look["styles"] != ["solid"] * 4:
        wrong.append(f"its outline is {look['widths']} {look['styles']} {look['colours']}, not a 2px ink line")
    if f"{ink} 4px 4px 0px" not in look["shadow"]:
        wrong.append(f"its shadow is {look['shadow']!r}, not a 4px 4px ink shadow with no blur")
    if look["radii"] != ["8px"] * 4:
        wrong.append(f"its corners are {look['radii']}, not the 8px label corner")
    if "Space Grotesk" not in look["family"]:
        wrong.append(f"its typeface stack is {look['family']!r}, not the Space Grotesk stack")
    assert not wrong, f"The plate of {gate!r} is not DESIGN's scene plate: {wrong}"


@then('the plate of the gate "{gate}" stands centred between the gate\'s legs, below its lanterns, facing the viewer')
def plate_place(context: Context, gate: str) -> None:
    on = page(context)
    plate = plate_of(context, gate)["box"]
    found = scene_objects(on)
    gates = [item for item in found if item["kind"] == "gate" and item["name"] == gate]
    assert gates, f"The scene draws no gate for {gate!r}."
    box = gates[0]["bare"]
    middle = (box["left"] + box["right"]) / 2
    plate_middle = (plate["left"] + plate["right"]) / 2
    assert abs(plate_middle - middle) <= box["width"] * 0.1, (
        f"The plate's centre {plate_middle:.1f} is not centred between the gate's legs at {middle:.1f}."
    )
    lanterns = [item for item in objects_of(found, "mark", "lantern") if item["name"] == gate]
    assert lanterns, f"The gate {gate!r} has no lanterns."
    lowest = max(item["box"]["bottom"] for item in lanterns)
    assert plate["top"] >= lowest - 2, f"The plate's top {plate['top']:.1f} is not below the lanterns at {lowest:.1f}."
    facing = run_js(on, "return facing(objectsOf('plate').find(p => p.getAttribute('data-scene-for') === argument));", gate)
    assert facing["z"] >= 0.99, f"The plate does not face the viewer: its face points {facing}."  # type: ignore[index]


@then('the plate of the gate "{gate}" stood still while the scene was watched')
def plate_still(context: Context, gate: str) -> None:
    looks = context.scene_looks
    seen = [next((item for item in looked_objects(look, "plate") if item["name"] == gate), None) for look in looks]
    assert all(seen), f"The plate of {gate!r} was not drawn at every look."
    first = seen[0]
    for item in seen[1:]:
        assert all(abs(item["box"][e] - first["box"][e]) <= 0.5 for e in ("left", "top", "right", "bottom")) and item["transforms"] == first["transforms"], (
            f"The plate of {gate!r} moved while the scene was watched: from {first['box']} to {item['box']}."
        )


@then('the plate of the gate "{gate}" is fully opaque')
def plate_opaque(context: Context, gate: str) -> None:
    plate_of(context, gate)
    found = run_js(
        page(context),
        """
        const el = objectsOf('plate').find(p => p.getAttribute('data-scene-for') === argument);
        return {opacity: chainOpacity(el), background: getComputedStyle(el).backgroundColor};
        """,
        gate,
    )
    assert found["opacity"] >= 0.999 and found["background"].startswith("rgb("), (  # type: ignore[index]
        f"The plate of {gate!r} is not opaque while the scene turns: {found}."
    )


@then("every plate reads its gate's whole name, at one text size, with no character cut off, hidden or replaced by an ellipsis")
def plates_whole(context: Context) -> None:
    found = plates(context)
    assert found, "The scene draws no plate."
    wrong = []
    for plate in found:
        if plate["text"] != " ".join(plate["name"].split()):
            wrong.append(f"the plate of {plate['name'][:40]!r} reads {plate['text'][:60]!r}")
        if plate["clipped"] or plate["outside"]:
            wrong.append(f"the plate of {plate['name'][:40]!r} cuts off or hides part of its name")
    sizes = {plate["fontSize"] for plate in found}
    if len(sizes) != 1:
        wrong.append(f"the plates' text is drawn at {sorted(sizes)}, not one size")
    assert not wrong, f"Not every plate reads its whole name at one size: {wrong}"


@then("the plate of the long name wraps onto more than one line")
def long_plate_wraps(context: Context) -> None:
    plate = plate_of(context, context.long_name)
    assert len(plate["lineTops"]) > 1, f"The plate of the long name is drawn on {len(plate['lineTops'])} line."


@then("every plate lies wholly clear of every part of the project view and of the header, at every place the pointer was")
def plates_clear(context: Context) -> None:
    assert plates(context), "The scene draws no plate."
    wrong = context.plates_over_parts
    assert not wrong, f"A plate overlaps a part or the header: {wrong[:6]}"


# ---------------------------------------------------------------------------------------------
# Then — the plate with no network


@then('the plate of the gate "{gate}" is drawn in a typeface on the computer')
def plate_local_typeface(context: Context, gate: str) -> None:
    plate_of(context, gate)
    found = page(context).evaluate(
        """async (gate) => {
            await document.fonts.ready;
            const el = [...document.querySelectorAll('[data-scene-object="plate"]')]
              .find(p => p.getAttribute('data-scene-for') === gate);
            const range = document.createRange();
            range.selectNodeContents(el);
            const width = [...range.getClientRects()].reduce((sum, r) => sum + r.width, 0);
            const family = getComputedStyle(el).fontFamily;
            const loaded = [...document.fonts].filter(f => f.status === 'loaded').map(f => f.family);
            return {width, family, loaded};
        }""",
        gate,
    )
    generic = ("sans-serif", "serif", "system-ui", "ui-sans-serif", "monospace", "ui-monospace")
    last = found["family"].split(",")[-1].strip().strip("\"'")
    assert found["width"] > 0, f"The plate of {gate!r} draws no text."
    assert not found["loaded"], f"Web fonts loaded with both font hosts blocked: {found['loaded']}"
    assert last in generic, f"The plate's typeface stack {found['family']!r} does not end in a typeface on the computer."
