"""What the scenarios of a kept step read from ka-desk's page: whether a step's line in *Running
now* says `done`, the chip that word stands on, the lines nested under a step's line, and what a
step's stone looks like in the scene. It defines no step.

While a project is open, ka-desk keeps the steps of the change in flight it has seen running. A step
the walk has gone past is drawn as one blue stone with no ball, and its line in *Running now* says
`done` (the change's spec, CP-672, CP-678 and CP-684). The word is exactly `done`, so a step may
name it. Every other word a step looks for is a name the scripted server gives, or a line the
product already shows.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`), and relies only on the contracts `features/steps/scene_and_frame_steps.py`
and `features/change_marks.py` name: `data-scene`, `data-scene-object`, `data-scene-mark` and
`data-scene-for` for the scene, and a part's lines as the items of its lists. It names no module
and no function of ka-desk's code.
"""

from __future__ import annotations

from approved_scene import INK, PRIMARY, WHITE, contrast, luminance, near
from approved_scene_measures import centre, march, outlined
from approved_scene_page import objects_of, scene_objects, scene_shot
from change_marks import OWN_TEXT_JS, PART_OF_JS
from playwright.sync_api import Page

RUNNING_NOW = "Running now"
DONE = "done"
STEP_LINE = "Step: "

# For the line of a part whose own words hold `line`: each element inside it, outside the lines
# nested under it, whose own words are exactly `word`, with the colours the browser draws it in and
# the ground of the nearest element around it that draws one; and the own words of each line nested
# directly under it.
_LINE_JS = """(argument) => {
    const partOf = """ + PART_OF_JS + """;
    const ownText = """ + OWN_TEXT_JS + """;
    const drawn = (el) => {
        const r = el.getBoundingClientRect();
        return r.width > 0 && r.height > 0
            && el.checkVisibility({opacityProperty: true, visibilityProperty: true});
    };
    const groundOf = (el) => {
        for (let at = el; at; at = at.parentElement) {
            const s = getComputedStyle(at);
            const m = s.backgroundColor.match(/[\\d.]+/g);
            if (m && (m.length < 4 || parseFloat(m[3]) > 0)) {
                return {colour: s.backgroundColor, element: at};
            }
        }
        return {colour: 'rgb(255, 255, 255)', element: null};
    };
    const section = partOf(argument.heading);
    if (!section) return null;
    const items = [...section.querySelectorAll('li')].filter((li) => ownText(li).includes(argument.line));
    return items.map((item) => {
        const words = [];
        for (const el of item.querySelectorAll('*')) {
            if (el.closest('li') !== item) continue;
            if (el.textContent.replace(/\\s+/g, ' ').trim() !== argument.word) continue;
            if ([...el.children].some((c) => c.textContent.replace(/\\s+/g, ' ').trim() === argument.word)) continue;
            if (!drawn(el)) continue;
            const s = getComputedStyle(el);
            const ground = groundOf(el);
            const gs = ground.element ? getComputedStyle(ground.element) : null;
            const px = (v) => parseFloat(v) || 0;
            words.push({
                colour: s.color,
                ground: ground.colour,
                chip: ground.element !== null && ground.element !== item && item.contains(ground.element),
                outlined: gs !== null && [gs.borderTopWidth, gs.borderRightWidth, gs.borderBottomWidth,
                                          gs.borderLeftWidth].every((w) => px(w) > 0),
                rounded: gs !== null && px(gs.borderTopLeftRadius) > 0,
            });
        }
        const nested = [];
        for (const list of item.querySelectorAll('ul, ol')) {
            if (list.closest('li') !== item) continue;
            for (const li of list.children) {
                if (li.tagName === 'LI') nested.push(ownText(li));
            }
        }
        return {own: ownText(item), words, nested};
    });
}"""


def rgb_of(css: str) -> tuple[float, ...]:
    """The red, green and blue of a computed CSS colour such as `rgb(31, 63, 209)`."""
    inside = css[css.index("(") + 1:css.rindex(")")]
    return tuple(float(part) for part in inside.replace("/", ",").split(",")[:3])


def lines_of(on: Page, line: str, word: str = DONE, heading: str = RUNNING_NOW) -> list[dict] | None:
    """Each line of the part headed `heading` whose own words hold `line`: its own words, each
    drawn element in it whose words are exactly `word`, and the lines nested directly under it.
    `None` when no part has that heading."""
    return on.evaluate(_LINE_JS, {"heading": heading, "line": line, "word": word})


def says(found: dict) -> bool:
    return bool(found["words"])


def step_lines(own_lines: list[str]) -> list[str]:
    """The step names of the lines that begin `Step: `, in the order they are drawn, without the
    words that follow the name on the line."""
    names = []
    for own in own_lines:
        if own.startswith(STEP_LINE):
            names.append(own[len(STEP_LINE):])
    return names


# ---------------------------------------------------------------------------------------------
# The scene


def stones_for(on: Page, name: str) -> list[dict]:
    return [item for item in objects_of(scene_objects(on), "stone") if item["name"] == name]


def balls_for(on: Page, name: str) -> list[dict]:
    return [item for item in objects_of(scene_objects(on), "mark", "ball") if item["name"] == name]


def stone_box(stone: dict) -> dict:
    return stone["own"] if stone["own"]["width"] > 0 else stone["bare"]


def stone_fill(on: Page, stone: dict) -> tuple[int, int, int] | None:
    """The colour at the middle of a stone, drawn with every mark and plate made invisible for the
    one look."""
    shot = scene_shot(on, ("mark", "plate"))
    return shot.at(*centre(stone_box(stone)))


def light_and_ringed(on: Page, stone: dict) -> tuple[bool, tuple[int, int, int] | None]:
    """Whether a stone is light-filled with an unbroken ink ring around it, as a running stone is
    drawn (DESIGN.md `{colors.paper}` with an ink outline), and its fill."""
    shot = scene_shot(on, ("mark", "plate"))
    box = stone_box(stone)
    cx, cy = centre(box)
    fill = shot.at(cx, cy)
    if fill is None or luminance(fill) < 0.75:
        return False, fill
    for dx, dy in ((1, 0), (-1, 0), (0, -1), (0, 1), (1, -1), (-1, -1), (1, 1), (-1, 1)):
        run = march(shot, (cx, cy), (dx, dy), max(box["width"], box["height"]) * 0.75 + 8)
        if not outlined(run, lambda p: luminance(p) >= 0.75, dark=0.1):
            return False, fill
    return True, fill


def is_blue(fill: tuple[int, int, int] | None) -> bool:
    """DESIGN.md's colour for completed steps, `{colors.primary}`, and neither light nor ink."""
    return (fill is not None and near(fill, PRIMARY, 24) and not near(fill, INK, 20)
            and luminance(fill) < 0.75)


def around_contrasts(on: Page, stone: dict) -> list[tuple[tuple[int, int, int], float]]:
    """The colours the scene draws just outside a stone, to its left, right, top and bottom, each
    with the contrast the stone's fill holds against it. A point that lies inside another stone is
    left out: what lies behind a stone is the water."""
    shot = scene_shot(on, ("mark", "plate"))
    box = stone_box(stone)
    cx, cy = centre(box)
    fill = shot.at(cx, cy)
    assert fill is not None, "The stone's middle lies outside the window."
    others = [stone_box(item) for item in objects_of(scene_objects(on), "stone") if item is not stone
              and stone_box(item) != box]
    found = []
    for x, y in ((box["left"] - 3, cy), (box["right"] + 3, cy), (cx, box["top"] - 3), (cx, box["bottom"] + 3)):
        if any(o["left"] <= x <= o["right"] and o["top"] <= y <= o["bottom"] for o in others):
            continue
        colour = shot.at(x, y)
        if colour is not None:
            found.append((colour, contrast(fill, colour)))
    return found


WHITE_CSS = "rgb({}, {}, {})".format(*WHITE)
PRIMARY_CSS = "rgb({}, {}, {})".format(*PRIMARY)
