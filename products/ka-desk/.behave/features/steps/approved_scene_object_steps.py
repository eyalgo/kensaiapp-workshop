"""The steps of the approved scene that look at the gate, the stones, the balls and the post: their colours,
their outlines, their sizes and the contrast they hold.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step measures, and the contract the design makes
testable to measure it, are `features/approved_scene.py`'s and `features/approved_scene_page.py`'s.
The words a step looks for are the names the scripted server gives. No step names a sentence of the
change's text.
"""

from __future__ import annotations

from approved_scene import FINISH, INK, PRIMARY, WATER, contrast, luminance, near
from approved_scene_measures import (
    REFERENCE_CAP_SIDE,
    REFERENCE_POST_HEIGHT,
    REFERENCE_POST_WIDTH,
    SIZE_TOLERANCE,
    centre,
    march,
    outlined,
    the_objects,
)
from approved_scene_page import objects_of, run_js, scene_objects, scene_shot
from behave import then
from behave.runner import Context
from motion_context import page


@then('the gate "{gate}" is drawn with two ink legs, a blue top beam with an ink outline spanning both, and two yellow lanterns with ink outlines hanging below the beam, one toward each leg')
def gate_look(context: Context, gate: str) -> None:
    on = page(context)
    gates = [item for item in the_objects(context, "gate") if item["name"] == gate]
    assert gates, f"The scene draws no gate for {gate!r}."
    box = gates[0]["box"]
    clip = {"x": box["left"] - 4, "y": box["top"] - 6, "width": box["width"] + 8, "height": box["height"] + 8}
    shot = scene_shot(on, ("plate",), clip)
    left, top, width, height = box["left"], box["top"], int(box["width"]), int(box["height"])
    rows = []
    for y in range(-5, int(height * 0.4)):
        rows.append((y, sum(1 for x in range(width) if (p := shot.at(left + x, top + y)) and near(p, PRIMARY, 30))))
    beam = [y for y, count in rows if count >= width * 0.3]
    assert beam and max(count for _y, count in rows) >= width * 0.6, (
        f"The gate {gate!r} has no blue top beam spanning it: the widest run of {PRIMARY} in its top "
        f"part is {max((c for _y, c in rows), default=0)} of {width} pixels."
    )
    beam_top, beam_bottom = min(beam), max(beam)
    above = [
        sum(1 for x in range(width) if (p := shot.at(left + x, top + y)) and luminance(p) < 0.08)
        for y in range(beam_top - 5, beam_top)
    ]
    assert max(above, default=0) >= width * 0.4, f"The gate's beam has no ink outline along its top: {above}."
    found = scene_objects(on)
    lanterns = [item for item in objects_of(found, "mark", "lantern") if item["name"] == gate]
    assert len(lanterns) == 2, f"The gate {gate!r} has {len(lanterns)} lanterns, not two."
    middle = (box["left"] + box["right"]) / 2
    sides = sorted(centre(item["box"])[0] < middle for item in lanterns)
    assert sides == [False, True], "The gate's lanterns do not hang one toward each leg."
    for item in lanterns:
        lx, ly = centre(item["box"])
        assert item["box"]["top"] >= top + beam_bottom - 3, f"A lantern of {gate!r} does not hang below the beam."
        pixel = shot.at(lx, ly)
        assert pixel is not None and near(pixel, FINISH, 30), f"A lantern of {gate!r} is filled {pixel}, not yellow."
        run = march(shot, (lx, ly), (1, 0), item["box"]["width"])
        assert outlined(run, lambda p: near(p, FINISH, 40), dark=0.1), f"A lantern of {gate!r} has no ink outline."
    band = range(int(height * 0.6), height - 1)
    for label, columns in (("left", range(0, max(1, width // 4))), ("right", range(width - max(1, width // 4), width))):
        best = max(
            sum(1 for y in band if (p := shot.at(left + x, top + y)) and luminance(p) < 0.08) for x in columns
        )
        assert best >= len(band) * 0.6, f"The gate {gate!r} has no ink {label} leg: at best {best} of {len(band)} pixels."


def stone_check(context: Context) -> list[tuple[dict, tuple[int, int, int] | None, bool]]:
    """For each stone the scene draws: the stone, its fill and whether an unbroken ink outline
    edges it."""
    on = page(context)
    stones = the_objects(context, "stone")
    shot = scene_shot(on, ("mark", "plate"))
    found = []
    for stone in stones:
        box = stone["own"] if stone["own"]["width"] > 0 else stone["bare"]
        cx, cy = centre(box)
        fill = shot.at(cx, cy)
        light = fill is not None and luminance(fill) >= 0.75
        edged = True
        for dx, dy in ((1, 0), (-1, 0), (0, -1), (0, 1), (1, -1), (-1, -1), (1, 1), (-1, 1)):
            run = march(shot, (cx, cy), (dx, dy), max(box["width"], box["height"]) * 0.75 + 8)
            if not outlined(run, lambda p: luminance(p) >= 0.75, dark=0.1):
                edged = False
        found.append((stone, fill, light and edged))
    return found


@then("every stone lies flat on the water plane, light-filled with an unbroken ink outline, and none is filled ink")
def stones_light(context: Context) -> None:
    on = page(context)
    flat = run_js(on, "return objectsOf('stone').map(el => [el.getAttribute('data-scene-for'), !!tiltedAncestor(el)]);")
    loose = [name for name, lies in flat if not lies]  # type: ignore[union-attr]
    assert not loose, f"These stones do not lie on a water plane tilted 64 degrees: {loose}"
    wrong = [
        f"{stone['name']!r} is filled {fill}" + ("" if ok else ", not light with an unbroken ink outline")
        for stone, fill, ok in stone_check(context)
        if not ok or (fill is not None and near(fill, INK, 20))
    ]
    assert not wrong, f"Not every running stone is light with an ink outline: {wrong}"


@then("every ball is blue with a 3px ink outline, and stands on its stone")
def balls_look(context: Context) -> None:
    on = page(context)
    balls = the_objects(context, "mark")
    balls = [item for item in balls if item["mark"] == "ball"]
    assert balls, "The scene draws no ball."
    stones = {item["name"]: item for item in objects_of(scene_objects(on), "stone")}
    shot = scene_shot(on, ("plate",))
    wrong = []
    for ball in balls:
        bx, by = centre(ball["box"])
        fill = shot.at(bx, by)
        if fill is None or not near(fill, PRIMARY, 24):
            wrong.append(f"the ball of {ball['name']!r} is filled {fill}, not {PRIMARY}")
            continue
        for direction in ((0, -1), (-1, -1), (1, -1)):
            run = march(shot, (bx, by), direction, ball["box"]["width"])
            if not outlined(run, lambda p: near(p, PRIMARY, 40), dark=0.06):
                wrong.append(f"the ball of {ball['name']!r} has no ink outline toward {direction}")
                break
        stone = stones.get(ball["name"])
        if stone is None or not (stone["own"]["left"] <= bx <= stone["own"]["right"]):
            wrong.append(f"the ball of {ball['name']!r} does not stand on its stone")
    outlines = run_js(
        on,
        """
        return objectsOf('mark').filter(m => m.getAttribute('data-scene-mark') === 'ball').map(m => {
          const disc = [m, ...m.querySelectorAll('*')].find(n => getComputedStyle(n).backgroundColor === 'rgb(31, 63, 209)');
          if (!disc) return [m.getAttribute('data-scene-for'), null];
          const s = getComputedStyle(disc);
          return [m.getAttribute('data-scene-for'), {
            widths: [s.borderTopWidth, s.borderRightWidth, s.borderBottomWidth, s.borderLeftWidth],
            colours: [s.borderTopColor, s.borderRightColor, s.borderBottomColor, s.borderLeftColor],
            shadow: s.boxShadow}];
        });
        """,
    )
    ink = "rgb(21, 23, 26)"
    for name, look in outlines:  # type: ignore[union-attr]
        bordered = look is not None and look["widths"] == ["3px"] * 4 and look["colours"] == [ink] * 4
        ringed = look is not None and f"{ink} 0px 0px 0px 3px" in look["shadow"]
        if not (bordered or ringed):
            wrong.append(f"the ball of {name!r} is not edged by a 3px ink outline: {look}")
    assert not wrong, f"Not every ball is the approved ball: {wrong}"


@then("every ball and every running stone hold at least 3 to 1 against what lies next to them, and a running stone's fill stands at least 3 to 1 from ink")
def contrasts_hold(context: Context) -> None:
    on = page(context)
    shot = scene_shot(on, ("plate",))
    stones = {}
    wrong = []
    for stone, fill, edged in stone_check(context):
        stones[stone["name"]] = fill
        if not edged:
            wrong.append(f"the stone {stone['name']!r} has no unbroken ink outline to hold its edge against the water")
        if fill is None or contrast(fill, INK) < 3:
            wrong.append(f"the stone {stone['name']!r} is filled {fill}, under 3 to 1 from ink")
    for ball in objects_of(scene_objects(on), "mark", "ball"):
        colour = shot.at(*centre(ball["box"]))
        under = stones.get(ball["name"])
        if colour is None or under is None or contrast(colour, under) < 3:
            wrong.append(f"the ball of {ball['name']!r} ({colour}) is under 3 to 1 against its stone ({under})")
    if contrast(INK, WATER) < 3:
        wrong.append("ink is under 3 to 1 against the water")
    assert not wrong, f"A shape that carries a step's state is under 3 to 1: {wrong}"


@then('the post "{post}" is a thin ink post with a light square cap with an ink outline, wider than the post, at the reference\'s size within 10%, standing upright on the water')
def post_look(context: Context, post: str) -> None:
    on = page(context)
    posts = [item for item in the_objects(context, "post") if item["name"] == post]
    assert posts, f"The scene draws no post for {post!r}."
    parts = run_js(
        on,
        """
        const el = objectsOf('post').find(p => p.getAttribute('data-scene-for') === argument);
        const px = (v) => parseFloat(v) || 0;
        const read = (s, w, h) => ({
          background: s.backgroundColor, shadow: s.boxShadow, width: w, height: h,
          borders: [s.borderTopWidth, s.borderRightWidth, s.borderBottomWidth, s.borderLeftWidth].map(px),
          colours: [s.borderTopColor, s.borderRightColor, s.borderBottomColor, s.borderLeftColor],
          radius: Math.max(px(s.borderTopLeftRadius), px(s.borderTopRightRadius)),
        });
        const found = [];
        for (const node of [el, ...el.querySelectorAll('*')]) {
          if (node instanceof HTMLElement) found.push(read(getComputedStyle(node), node.offsetWidth, node.offsetHeight));
          for (const pseudo of ['::before', '::after']) {
            const s = getComputedStyle(node, pseudo);
            if (!s.content || s.content === 'none' || s.content === 'normal') continue;
            const box = s.boxSizing === 'border-box' ? [px(s.width), px(s.height)]
              : [px(s.width) + px(s.paddingLeft) + px(s.paddingRight) + px(s.borderLeftWidth) + px(s.borderRightWidth),
                 px(s.height) + px(s.paddingTop) + px(s.paddingBottom) + px(s.borderTopWidth) + px(s.borderBottomWidth)];
            found.push(read(s, box[0], box[1]));
          }
        }
        return {found, tilted: !!tiltedAncestor(el), facing: facing(el)};
        """,
        post,
    )
    ink, paper, white = "rgb(21, 23, 26)", "rgb(251, 251, 246)", "rgb(255, 255, 255)"
    bodies = [p for p in parts["found"] if p["background"] == ink]  # type: ignore[index]
    caps = [p for p in parts["found"] if p["background"] in (paper, white)]  # type: ignore[index]
    assert bodies, f"The post {post!r} draws no ink post."
    assert caps, f"The post {post!r} draws no light cap."
    body = max(bodies, key=lambda p: p["height"])
    cap = max(caps, key=lambda p: p["width"] * p["height"])
    wrong = []
    outline = all(w >= 1 for w in cap["borders"]) and all(c == ink for c in cap["colours"])
    if not outline and not (ink in cap["shadow"] and " 0px 0px 0px " in cap["shadow"] + " "):
        wrong.append(f"its cap has no ink outline ({cap['borders']} {cap['colours']} {cap['shadow']!r})")
    if cap["width"] <= body["width"]:
        wrong.append(f"its cap ({cap['width']}px) is not wider than the post ({body['width']}px)")
    side = (cap["width"] + cap["height"]) / 2
    if not 0.8 <= cap["width"] / max(cap["height"], 1) <= 1.25:
        wrong.append(f"its cap is {cap['width']} by {cap['height']}, not square")
    for label, value, reference in (
        ("post's width", body["width"], REFERENCE_POST_WIDTH),
        ("post's height", body["height"], REFERENCE_POST_HEIGHT),
        ("cap's side", side, REFERENCE_CAP_SIDE),
    ):
        if abs(value - reference) > reference * SIZE_TOLERANCE:
            wrong.append(f"its {label} is {value:.1f}px, not within 10% of the reference's {reference:g}px")
    if body["radius"] >= body["width"] / 2:
        wrong.append("its post is a pill with a round top")
    if not parts["tilted"] or parts["facing"]["z"] < 0.99:  # type: ignore[index]
        wrong.append(f"it does not stand upright on the water plane facing the viewer ({parts['facing']})")  # type: ignore[index]
    assert not wrong, f"The post {post!r} is not the approved post: {wrong}"
