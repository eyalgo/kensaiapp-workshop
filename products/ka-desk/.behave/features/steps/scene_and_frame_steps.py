"""The steps of the scenarios in which the project view draws the scene behind its parts, stands the
parts in two turned columns with the trail band at the bottom centre, and keeps every part readable,
reachable and still.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). A step finds a part of the project view by its heading, as
a person reading the screen does, and measures where the browser draws it.

The scene is hidden from assistive technology and need show no words, so nothing a person reads
tells its objects apart. What these scenarios rely on to find them, and nothing more — the contract
the design makes testable through the browser way in:

1. **The scene.** While a scene is drawn, it is the one element of the page that carries the
   attribute `data-scene`. While none is drawn, no element carries it.
2. **Its objects.** Each object the scene draws is an element inside the scene that carries
   `data-scene-object`, whose value is its kind: `water`, `sky`, `horizon`, `path`, `stone`,
   `gate`, `post`, or `mark` for an object that marks one stone or one gate. Everything an object
   draws lies inside the element that carries its kind.
3. **What each stands for.** Each stone, gate, post and mark carries `data-scene-for`, whose value
   is the name, exactly as the server gives it, of the step or station it stands for or marks.

An object is drawn when the browser draws it: its box has a width and a height, and it is neither
hidden nor wholly transparent. One object is nearer than another when the bottom edge of its drawn
box lies lower in the window, and farther when it lies higher (the change's spec, CP-443).

A part is turned when the browser draws it turned about an axis: the direction its face points,
worked out from every transform the browser computes for it and for each element around it, leans
left or right of straight out of the screen by more than about one degree.

The words a step looks for are the parts' headings, which the change keeps as they are, "Copy
path" and "Copied", "Reading the journey", which a part shows until its first reading lands, and the
words the scripted server itself gives. No step names a sentence of the change's text.
"""

from __future__ import annotations

import re
import time
from collections.abc import Callable
from pathlib import Path

from behave import given, then, when
from behave.runner import Context
from journey_server_fixture import ScriptedServer, station_path
from ka_desk import Desk, new_desk
from playwright.sync_api import Locator, Page, expect

COPY_PATH = "Copy path"
COPIED = "Copied"
# What a part says until its first reading lands (docs/CONTENT.md; UXD UX-S1). The base shows it.
BEING_READ = "Reading the journey"
PART_HEADINGS = (
    "What waits on you",
    "Running now",
    "Where the project stands",
    "Seeds not yet picked",
    "Walked so far",
)
DRAWN_KINDS = ("water", "sky", "horizon", "path", "stone", "gate", "post", "mark")

SCREEN_TIMEOUT_MS = 60_000
LOST_TIMEOUT_MS = 90_000
TWO_SECONDS_MS = 2_000
SETTLE_SECONDS = 0.5
POLL_SECONDS = 0.1
# The sine of about one degree: a face that leans less than this is not turned.
TURN = 0.02
TAB_LIMIT = 120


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


def table_names(context: Context, column: str) -> list[str]:
    assert context.table is not None
    return [row[column] for row in context.table]


# What every look at the page shares: whether an element is drawn, its box, the part it lies in,
# and the direction its face points once every transform around it is applied.
_COMMON_JS = r"""
const drawn = (el) => {
  const r = el.getBoundingClientRect();
  if (r.width <= 0 || r.height <= 0) return false;
  return el.checkVisibility({opacityProperty: true, visibilityProperty: true});
};
const box = (el) => {
  const r = el.getBoundingClientRect();
  return {left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height};
};
const HEADINGS = %HEADINGS%;
const partOf = (el) => {
  for (let node = el; node; node = node.parentElement) {
    if (node.tagName !== 'SECTION') continue;
    const heading = node.querySelector('h1, h2, h3, h4, h5, h6, [role=heading]');
    const name = heading ? heading.textContent.trim() : '';
    if (HEADINGS.includes(name)) return name;
  }
  return null;
};
const partNamed = (name) => {
  for (const heading of document.querySelectorAll('h1, h2, h3, h4, h5, h6, [role=heading]')) {
    if (heading.textContent.trim() !== name) continue;
    const section = heading.closest('section');
    if (section) return section;
  }
  return null;
};
const rotateOf = (value) => {
  if (!value || value === 'none') return '';
  const t = value.trim().split(/\s+/);
  if (t.length === 1) return `rotate(${t[0]})`;
  if (t.length === 2) return `rotate${t[0].toUpperCase()}(${t[1]})`;
  return `rotate3d(${t[0]}, ${t[1]}, ${t[2]}, ${t[3]})`;
};
const scaleOf = (value) => {
  if (!value || value === 'none') return '';
  const t = value.trim().split(/\s+/);
  return `scale3d(${t[0]}, ${t[1] ?? t[0]}, ${t[2] ?? 1})`;
};
const ownMatrix = (el) => {
  const style = getComputedStyle(el);
  let m = new DOMMatrix();
  const rotate = rotateOf(style.rotate);
  if (rotate) m = m.multiply(new DOMMatrix(rotate));
  const scale = scaleOf(style.scale);
  if (scale) m = m.multiply(new DOMMatrix(scale));
  if (style.transform && style.transform !== 'none') m = m.multiply(new DOMMatrix(style.transform));
  return m;
};
const facing = (el) => {
  let m = ownMatrix(el);
  for (let node = el.parentElement; node; node = node.parentElement) m = ownMatrix(node).multiply(m);
  const n = m.transformPoint(new DOMPoint(0, 0, 1, 0));
  const length = Math.hypot(n.x, n.y, n.z) || 1;
  return {x: n.x / length, y: n.y / length, z: n.z / length, m11: m.m11, m22: m.m22};
};
const inside = (el, x, y) => {
  const hit = document.elementFromPoint(x, y);
  return !!hit && (hit === el || el.contains(hit));
};
const samplePoints = (r) => {
  const points = [];
  for (const fx of [0.25, 0.5, 0.75]) {
    for (const fy of [0.25, 0.5, 0.75]) {
      if (fx !== 0.5 && fy !== 0.5) continue;
      points.push([r.left + r.width * fx, r.top + r.height * fy]);
    }
  }
  return points;
};
""".replace("%HEADINGS%", repr(list(PART_HEADINGS)).replace("'", '"'))


def run_js(on: Page, body: str, argument: object = None) -> object:
    return on.evaluate("(argument) => {" + _COMMON_JS + body + "}", argument)


_SCENE_JS = r"""
const scenes = document.querySelectorAll('[data-scene]');
if (scenes.length === 0) return {count: 0, objects: [], words: [], box: null};
const scene = scenes[0];
const objects = [];
for (const el of scene.querySelectorAll('[data-scene-object]')) {
  if (!drawn(el)) continue;
  objects.push({kind: el.getAttribute('data-scene-object'),
                name: el.getAttribute('data-scene-for'),
                box: box(el)});
}
const words = (scene.innerText || '').split('\n').map(line => line.trim()).filter(Boolean);
return {count: scenes.length, objects, words, box: box(scene)};
"""


def scene(on: Page) -> dict:
    return run_js(on, _SCENE_JS)  # type: ignore[return-value]


def the_scene(on: Page) -> dict:
    """The scene, once one is drawn; fails when none is drawn within the screen's time."""
    wait_until(
        lambda: scene(on)["count"] == 1 and bool(scene(on)["objects"]),
        SCREEN_TIMEOUT_MS,
        lambda: (
            f"No scene is drawn: {scene(on)['count']} elements carry data-scene, "
            f"drawing {len(scene(on)['objects'])} objects."
        ),
    )
    return scene(on)


def objects_of(drawn: dict, kind: str) -> list[dict]:
    return [item for item in drawn["objects"] if item["kind"] == kind]


def near_to_far(items: list[dict]) -> list[str]:
    return [item["name"] for item in sorted(items, key=lambda item: -item["box"]["bottom"])]


def check_kind_near_to_far(drawn: dict, kind: str, names: list[str]) -> str | None:
    items = objects_of(drawn, kind)
    found = sorted(item["name"] or "" for item in items)
    if found != sorted(names):
        return f"The scene draws these {kind}s: {found}, not {sorted(names)}."
    bottoms = [item["box"]["bottom"] for item in sorted(items, key=lambda item: names.index(item["name"]))]
    if any(later >= earlier for earlier, later in zip(bottoms, bottoms[1:])):
        return (
            f"The scene's {kind}s are not drawn from near to far in the order {names}: "
            f"from near to far they read {near_to_far(items)}, with bottom edges {bottoms}."
        )
    return None


def part_boxes(on: Page) -> dict[str, dict]:
    return run_js(  # type: ignore[return-value]
        on,
        """
        const found = {};
        for (const name of HEADINGS) {
          const section = partNamed(name);
          if (section) found[name] = box(section);
        }
        return found;
        """,
    )


def window_size(on: Page) -> dict:
    return on.evaluate("() => ({width: window.innerWidth, height: window.innerHeight})")


def part_facings(on: Page) -> dict[str, dict]:
    return run_js(  # type: ignore[return-value]
        on,
        """
        const found = {};
        for (const name of HEADINGS) {
          const section = partNamed(name);
          if (section) found[name] = facing(section);
        }
        return found;
        """,
    )


def wait_for_parts(on: Page) -> None:
    wait_until(
        lambda: len(part_boxes(on)) == len(PART_HEADINGS),
        SCREEN_TIMEOUT_MS,
        lambda: f"The project view does not show all five parts: {sorted(part_boxes(on))}.",
    )


def open_wide(context: Context, width: int, height: int) -> None:
    mac = desk(context)
    mac.viewport_width = width
    mac.open()
    page(context).set_viewport_size({"width": width, "height": height})


# ---------------------------------------------------------------------------------------------
# Given


@given('the project "{project}" has {count:d} seeds not yet picked on its disk')
def seeds_on_disk(context: Context, project: str, count: int) -> None:
    instance = Path(server(context).instance)
    folder = instance / "system" / "projects" / project / "journey" / "nemawashi"
    folder.mkdir(parents=True, exist_ok=True)
    for index in range(count):
        (folder / f"seed-{index + 1:02d}.md").write_text(
            f"# Seed {index + 1}\n\nA seed not yet picked, for a scenario.\n", encoding="utf-8"
        )


# ---------------------------------------------------------------------------------------------
# When


@when("ka-desk is opened in a window {width:d} by {height:d} CSS pixels")
def opened_in_a_window(context: Context, width: int, height: int) -> None:
    open_wide(context, width, height)


@when("ka-desk is opened with reduced motion in a window {width:d} by {height:d} CSS pixels")
def opened_reduced_in_a_window(context: Context, width: int, height: int) -> None:
    desk(context).reduced_motion = True
    open_wide(context, width, height)


@when("the owner sets the text size to 200%")
def text_at_200(context: Context) -> None:
    on = page(context)
    on.evaluate("() => { document.documentElement.style.fontSize = '200%'; }")
    time.sleep(SETTLE_SECONDS)


@when("the scene is noted as it is")
def note_scene(context: Context) -> None:
    context.noted_scene = the_scene(page(context))


@when("the owner moves the pointer across the whole window")
def move_pointer(context: Context) -> None:
    on = page(context)
    context.parts_before_pointer = part_boxes(on)
    size = window_size(on)
    for fy in (0.2, 0.5, 0.8):
        for fx in (0.05, 0.25, 0.5, 0.75, 0.95):
            on.mouse.move(size["width"] * fx, size["height"] * fy, steps=4)
    time.sleep(SETTLE_SECONDS)


@when("the owner clicks on the water, where no part is drawn")
def click_water(context: Context) -> None:
    on = page(context)
    drawn = the_scene(on)
    point = run_js(
        on,
        """
        const waters = argument;
        for (const w of waters) {
          for (let fy = 0.1; fy < 1; fy += 0.1) {
            for (let fx = 0.05; fx < 1; fx += 0.05) {
              const x = w.left + w.width * fx, y = w.top + w.height * fy;
              if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) continue;
              const hit = document.elementFromPoint(x, y);
              if (!hit) continue;
              if (hit.closest('section, header, [role=banner], button, a, input, [role=button]')) continue;
              return [x, y];
            }
          }
        }
        return null;
        """,
        [item["box"] for item in objects_of(drawn, "water")],
    )
    assert point is not None, "No point of the water is free of the parts and the header."
    context.before_click = {
        "text": on.locator("body").inner_text(),
        "url": on.url,
        "parts": part_boxes(on),
        "scene": [(item["kind"], item["name"]) for item in scene(on)["objects"]],
    }
    x, y = point  # type: ignore[misc]
    on.mouse.click(x, y)
    time.sleep(SETTLE_SECONDS)


@when('the owner clicks the middle of the "Copy path" beside the open station "{station}"')
def click_middle_of_copy(context: Context, station: str) -> None:
    on = page(context)
    shown = server(context).shown(station_path(station), context.open_project)
    path_text = on.get_by_text(shown, exact=False).last
    expect(path_text).to_be_visible(timeout=SCREEN_TIMEOUT_MS)
    row = path_text.locator("xpath=ancestor-or-self::*[.//button or .//*[@role='button']][1]")
    control = row.get_by_role("button", name=re.compile(rf"^({COPY_PATH}|{COPIED})$")).first
    expect(control).to_be_visible()
    found = control.bounding_box()
    assert found is not None, "The \"Copy path\" control has no box on the screen."
    on.mouse.click(found["x"] + found["width"] / 2, found["y"] + found["height"] / 2)


# ---------------------------------------------------------------------------------------------
# Then — the scene


@then("no scene is drawn")
def no_scene(context: Context) -> None:
    on = page(context)
    time.sleep(SETTLE_SECONDS)
    count = scene(on)["count"]
    assert count == 0, f"{count} elements carry data-scene on a body that draws no scene."


@then("the scene is drawn across the window's full width, from the header down to the window's bottom")
def scene_spans(context: Context) -> None:
    on = page(context)
    drawn = the_scene(on)
    size = window_size(on)
    header_bottom = on.evaluate(
        "() => { const h = document.querySelector('header, [role=banner]');"
        " return h ? h.getBoundingClientRect().bottom : 0; }"
    )
    found = drawn["box"]
    assert found["left"] <= 1 and found["right"] >= size["width"] - 1, (
        f"The scene spans {found['left']} to {found['right']}, not the window's width {size['width']}."
    )
    assert found["top"] <= header_bottom + 1 and found["bottom"] >= size["height"] - 1, (
        f"The scene spans {found['top']} to {found['bottom']}, not from the header's bottom "
        f"{header_bottom} to the window's bottom {size['height']}."
    )


@then("every part of the project view stands in front of the scene")
def parts_in_front(context: Context) -> None:
    on = page(context)
    the_scene(on)
    wait_for_parts(on)
    found = run_js(
        on,
        """
        const scene = document.querySelector('[data-scene]');
        const sceneBox = scene.getBoundingClientRect();
        const wrong = [];
        for (const name of HEADINGS) {
          const section = partNamed(name);
          const heading = section.querySelector('h1, h2, h3, h4, h5, h6, [role=heading]');
          const r = heading.getBoundingClientRect();
          const x = r.left + r.width / 2, y = r.top + r.height / 2;
          if (y < 0 || y >= innerHeight) continue;
          const over = x >= sceneBox.left && x <= sceneBox.right && y >= sceneBox.top && y <= sceneBox.bottom;
          if (!over) wrong.push(`${name}: its heading is not over the scene`);
          else if (!inside(heading, x, y)) wrong.push(`${name}: its heading is not in front`);
        }
        return wrong;
        """,
    )
    assert not found, f"Not every part stands in front of the scene: {found}"


@then("the scene draws water, a sky and a horizon")
def water_sky_horizon(context: Context) -> None:
    drawn = the_scene(page(context))
    for kind in ("water", "sky", "horizon"):
        assert objects_of(drawn, kind), f"The scene draws no {kind}."


@then("the scene draws these {kind}s, from near to far")
def kinds_near_to_far(context: Context, kind: str) -> None:
    assert kind in ("stone", "gate", "post"), kind
    names = table_names(context, "name")
    on = page(context)
    wait_until(
        lambda: check_kind_near_to_far(the_scene(on), kind, names) is None,
        SCREEN_TIMEOUT_MS,
        lambda: check_kind_near_to_far(the_scene(on), kind, names) or "",
    )
    context.drawn_before = the_scene(on)


@then("every post the scene draws is farther than every gate it draws")
def posts_past_gates(context: Context) -> None:
    drawn = the_scene(page(context))
    gates = objects_of(drawn, "gate")
    posts = objects_of(drawn, "post")
    assert gates and posts, f"The scene draws {len(gates)} gates and {len(posts)} posts."
    nearest_post = max(post["box"]["bottom"] for post in posts)
    farthest_gate = min(gate["box"]["bottom"] for gate in gates)
    assert nearest_post < farthest_gate, (
        f"A post is not farther than every gate: the nearest post's bottom edge is at "
        f"{nearest_post}, the farthest gate's at {farthest_gate}."
    )


@then("the scene draws a path")
def draws_path(context: Context) -> None:
    drawn = the_scene(page(context))
    assert objects_of(drawn, "path"), "The scene draws no path."


@then("the scene draws no stone and no post")
def no_stone_no_post(context: Context) -> None:
    drawn = the_scene(page(context))
    for kind in ("stone", "post"):
        found = objects_of(drawn, kind)
        assert not found, f"The scene draws {kind}s: {[item['name'] for item in found]}."


@then("the scene draws no stone")
def no_stone(context: Context) -> None:
    drawn = the_scene(page(context))
    found = objects_of(drawn, "stone")
    assert not found, f"The scene draws stones: {[item['name'] for item in found]}."


@then('the scene draws nothing for "{name}"')
def nothing_for(context: Context, name: str) -> None:
    drawn = the_scene(page(context))
    found = [item["kind"] for item in drawn["objects"] if item["name"] == name]
    assert not found, f"The scene draws {found} for {name!r}."


@then(
    "the scene draws nothing but water, sky, horizon, a path, stones, gates, posts and marks of "
    "the stones and gates it draws"
)
def closed_set(context: Context) -> None:
    on = page(context)
    drawn = the_scene(on)
    wrong = [item for item in drawn["objects"] if item["kind"] not in DRAWN_KINDS]
    assert not wrong, f"The scene draws objects of other kinds: {wrong}"
    marked = {item["name"] for item in drawn["objects"] if item["kind"] in ("stone", "gate")}
    stray = [item for item in objects_of(drawn, "mark") if item["name"] not in marked]
    assert not stray, f"The scene draws marks of no stone or gate it draws: {stray}"
    unlabelled = run_js(
        on,
        """
        const scene = document.querySelector('[data-scene]');
        const found = [];
        for (const el of scene.querySelectorAll('*')) {
          if (el.children.length > 0 || !drawn(el)) continue;
          if (!el.closest('[data-scene-object]')) found.push(el.outerHTML.slice(0, 160));
        }
        return found;
        """,
    )
    assert not unlabelled, f"The scene draws objects that are none of its kinds: {unlabelled}"


@then("every word the scene shows is shown by a part of the project view")
def scene_words_in_parts(context: Context) -> None:
    on = page(context)
    drawn = the_scene(on)
    parts_text = run_js(
        on,
        """
        return HEADINGS.map(name => partNamed(name)).filter(Boolean)
          .map(section => section.innerText).join('\\n');
        """,
    )
    missing = [line for line in drawn["words"] if line not in parts_text]  # type: ignore[operator]
    assert not missing, f"The scene shows words no part shows: {missing}"


@then("the scene draws water, a sky and a horizon only, with no path, no stone, no gate and no post")
def only_water(context: Context) -> None:
    on = page(context)

    def bare() -> bool:
        drawn = scene(on)
        kinds = {item["kind"] for item in drawn["objects"]}
        return drawn["count"] == 1 and {"water", "sky", "horizon"} <= kinds and not (
            kinds & {"path", "stone", "gate", "post", "mark"}
        )

    wait_until(
        bare,
        SCREEN_TIMEOUT_MS,
        lambda: f"The scene draws {[(i['kind'], i['name']) for i in scene(on)['objects']]}.",
    )


@then('within 2 seconds, the scene draws a gate for "{station}"')
def gate_within_two_seconds(context: Context, station: str) -> None:
    on = page(context)
    left = max(1, int(TWO_SECONDS_MS - (time.monotonic() - context.changed_at) * 1000))
    wait_until(
        lambda: any(item["name"] == station for item in objects_of(scene(on), "gate")),
        left,
        lambda: f"Within 2 seconds the scene draws no gate for {station!r}: "
        f"{[(i['kind'], i['name']) for i in scene(on)['objects']]}.",
    )


def _layout(drawn: dict) -> list[tuple]:
    return sorted(
        (
            item["kind"],
            item["name"] or "",
            round(item["box"]["left"]),
            round(item["box"]["top"]),
            round(item["box"]["right"]),
            round(item["box"]["bottom"]),
        )
        for item in drawn["objects"]
    )


@then("for {seconds:g} seconds, the scene draws exactly what it drew when it was noted")
def scene_unchanged(context: Context, seconds: float) -> None:
    on = page(context)
    noted = _layout(context.noted_scene)
    deadline = time.monotonic() + seconds
    while True:
        now = _layout(scene(on))
        assert now == noted, f"The scene changed from {noted} to {now}."
        if time.monotonic() >= deadline:
            return
        time.sleep(POLL_SECONDS * 2)


@then("the scene adds no element for the station's name")
def scene_adds_no_element(context: Context) -> None:
    on = page(context)
    the_scene(on)
    found = on.evaluate(
        "() => { const s = document.querySelector('[data-scene]');"
        " return [s.querySelectorAll('img').length, s.querySelectorAll('[onerror]').length]; }"
    )
    assert found == [0, 0], f"The scene holds {found[0]} images and {found[1]} elements with onerror."
    assert not desk(context).dialogs, f"A dialog opened: {desk(context).dialogs}"


# ---------------------------------------------------------------------------------------------
# Then — the scene is out of the way


@then("the scene and everything in it are hidden from assistive technology")
def scene_hidden(context: Context) -> None:
    on = page(context)
    the_scene(on)
    hidden = on.evaluate(
        "() => !!document.querySelector('[data-scene]').closest('[aria-hidden=\"true\"], [inert]')"
    )
    assert hidden, "The scene is not hidden from assistive technology: neither it nor an element around it is aria-hidden or inert."


@then("nothing in the scene can take focus")
def scene_unfocusable(context: Context) -> None:
    on = page(context)
    the_scene(on)
    found = on.evaluate(
        """() => {
            const scene = document.querySelector('[data-scene]');
            const inert = !!scene.closest('[inert]');
            const found = [];
            for (const el of [scene, ...scene.querySelectorAll('*')]) {
              const control = el.matches('button, a[href], input, select, textarea, [contenteditable=""], [contenteditable=true]');
              if (control || (!inert && el.tabIndex >= 0) || el.hasAttribute('tabindex') && Number(el.getAttribute('tabindex')) >= 0) {
                found.push(el.outerHTML.slice(0, 160));
              }
            }
            return found;
        }"""
    )
    assert not found, f"Elements in the scene can take focus: {found}"


def _tab_walk(on: Page, each: Callable[[], object] | None = None) -> list[dict]:
    """Press Tab until focus comes back to where it started, and give each stop."""
    on.evaluate("() => { window.__kaDeskTabIds = new WeakMap(); window.__kaDeskTabNext = 0; }")
    stops: list[dict] = []
    seen: set[int] = set()
    for _ in range(TAB_LIMIT):
        on.keyboard.press("Tab")
        stop = run_js(
            on,
            """
            const el = document.activeElement;
            if (!el || el === document.body || el === document.documentElement) return null;
            if (!window.__kaDeskTabIds.has(el)) window.__kaDeskTabIds.set(el, window.__kaDeskTabNext++);
            const scene = document.querySelector('[data-scene]');
            const r = el.getBoundingClientRect();
            const covered = samplePoints(r).filter(([x, y]) => !inside(el, x, y));
            return {
              id: window.__kaDeskTabIds.get(el),
              inScene: !!scene && scene.contains(el),
              part: partOf(el),
              html: el.outerHTML.slice(0, 120),
              box: box(el),
              covered: covered.length,
            };
            """,
        )
        if stop is None:
            continue
        if stop["id"] in seen:  # type: ignore[index]
            break
        seen.add(stop["id"])  # type: ignore[index]
        stops.append(stop)  # type: ignore[arg-type]
    return stops


@then("pressing Tab through the whole project view never stops in the scene")
def tab_skips_scene(context: Context) -> None:
    on = page(context)
    the_scene(on)
    stops = _tab_walk(on)
    assert stops, "Tab reaches no control of the project view."
    in_scene = [stop["html"] for stop in stops if stop["inScene"]]
    assert not in_scene, f"Tab stops in the scene: {in_scene}"


@then('a click at any point of every "Copy path" reaches that control')
def clicks_reach_controls(context: Context) -> None:
    on = page(context)
    found = run_js(
        on,
        """
        const wrong = [];
        let checked = 0;
        for (const el of document.querySelectorAll('button')) {
          if (!['Copy path', 'Copied'].includes(el.textContent.trim()) || !drawn(el)) continue;
          const r = el.getBoundingClientRect();
          if (r.top < 0 || r.bottom > innerHeight) continue;
          checked += 1;
          for (const [x, y] of samplePoints(r)) {
            if (!inside(el, x, y)) {
              const hit = document.elementFromPoint(x, y);
              wrong.push(`(${Math.round(x)}, ${Math.round(y)}) reaches ${hit ? hit.outerHTML.slice(0, 120) : 'nothing'}`);
            }
          }
        }
        return {checked, wrong};
        """,
    )
    assert found["checked"] > 0, 'No "Copy path" is drawn in the window.'  # type: ignore[index]
    assert not found["wrong"], f'A click on a "Copy path" does not reach it: {found["wrong"]}'  # type: ignore[index]


@then("no part of the project view still says the journey is being read")
def every_reading_landed(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: BEING_READ not in on.locator("body").inner_text(),
        SCREEN_TIMEOUT_MS,
        lambda: f"A part still says {BEING_READ!r}: {on.locator('body').inner_text()!r}",
    )


@then("the screen is as it was before the click")
def unchanged_by_click(context: Context) -> None:
    on = page(context)
    before = context.before_click
    assert on.url == before["url"], f"The page went to {on.url}."
    assert on.locator("body").inner_text() == before["text"], "The click changed the words on the screen."
    assert part_boxes(on) == before["parts"], "The click moved a part."
    now = [(item["kind"], item["name"]) for item in scene(on)["objects"]]
    assert now == before["scene"], f"The click changed the scene from {before['scene']} to {now}."


# ---------------------------------------------------------------------------------------------
# Then — the frame


@then("these parts stand left of the window's centre, one above the next in this order")
def left_column(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    names = table_names(context, "part")
    boxes = part_boxes(on)
    centre = window_size(on)["width"] / 2
    for name in names:
        assert boxes[name]["right"] <= centre, (
            f"{name!r} does not stand left of the window's centre {centre}: it spans "
            f"{boxes[name]['left']} to {boxes[name]['right']}."
        )
    tops = [boxes[name]["top"] for name in names]
    assert all(later > earlier for earlier, later in zip(tops, tops[1:])), (
        f"The parts {names} do not stand one above the next: their tops are {tops}."
    )
    context.left_parts = names


@then('"{name}" stands right of the window\'s centre')
def right_column(context: Context, name: str) -> None:
    on = page(context)
    wait_for_parts(on)
    found = part_boxes(on)[name]
    centre = window_size(on)["width"] / 2
    assert found["left"] >= centre, (
        f"{name!r} does not stand right of the window's centre {centre}: it spans "
        f"{found['left']} to {found['right']}."
    )


@then(
    '"Walked so far" lies between the two columns, centred in the window within 1 CSS pixel, '
    "with its top below the window's middle"
)
def trail_band(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    boxes = part_boxes(on)
    size = window_size(on)
    band = boxes["Walked so far"]
    left_edge = max(boxes[name]["right"] for name in context.left_parts)
    right_edge = boxes["Where the project stands"]["left"]
    assert band["left"] >= left_edge - 1 and band["right"] <= right_edge + 1, (
        f"The trail band spans {band['left']} to {band['right']}, not between the columns, "
        f"which end at {left_edge} and begin at {right_edge}."
    )
    middle = (band["left"] + band["right"]) / 2
    assert abs(middle - size["width"] / 2) <= 1, (
        f"The trail band's centre is at {middle}, not within 1 CSS pixel of {size['width'] / 2}."
    )
    assert band["top"] > size["height"] / 2, (
        f"The trail band's top is at {band['top']}, not below the window's middle {size['height'] / 2}."
    )


@then("these parts are turned about a vertical axis to face {side}, toward the window's centre")
def turned_toward_centre(context: Context, side: str) -> None:
    assert side in ("left", "right"), side
    on = page(context)
    wait_for_parts(on)
    facings = part_facings(on)
    for name in table_names(context, "part"):
        lean = facings[name]["x"]
        turned = lean > TURN if side == "right" else lean < -TURN
        assert turned, f"{name!r} is not turned to face {side}: its face leans {lean:.3f} sideways."
        assert abs(facings[name]["y"]) < TURN, (
            f"{name!r} is turned about an axis that is not vertical: its face leans "
            f"{facings[name]['y']:.3f} up or down."
        )


@then('"{name}" is not turned')
def not_turned(context: Context, name: str) -> None:
    on = page(context)
    wait_for_parts(on)
    found = part_facings(on)[name]
    assert abs(found["x"]) < TURN and abs(found["y"]) < TURN, (
        f"{name!r} is turned: its face leans {found['x']:.3f} sideways and {found['y']:.3f} up or down."
    )


@then("no part's text is mirrored")
def not_mirrored(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    for name, found in part_facings(on).items():
        assert found["z"] > 0 and found["m11"] > 0 and found["m22"] > 0, (
            f"{name!r} is drawn mirrored or facing away: {found}."
        )


@then("no part is drawn with a 3D turn")
def no_part_turned(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    turned = {
        name: (round(found["x"], 3), round(found["y"], 3))
        for name, found in part_facings(on).items()
        if abs(found["x"]) >= TURN or abs(found["y"]) >= TURN
    }
    assert not turned, f"These parts are drawn turned: {turned}"


@then("the parts' headings come in this order on the page")
def reading_order(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    names = table_names(context, "part")
    order = run_js(
        on,
        """
        const found = [];
        for (const heading of document.querySelectorAll('h1, h2, h3, h4, h5, h6, [role=heading]')) {
          const name = heading.textContent.trim();
          if (HEADINGS.includes(name) && heading.closest('section')) found.push(name);
        }
        return found;
        """,
    )
    assert order == names, f"The parts are read in the order {order}, not {names}."
    owned = on.evaluate("() => document.querySelectorAll('[aria-owns], [aria-flowto]').length")
    assert owned == 0, "An element reorders what assistive technology reads with aria-owns or aria-flowto."
    context.part_order = names


@then("pressing Tab through the project view reaches the parts' controls in that order")
def tab_order(context: Context) -> None:
    on = page(context)
    order = context.part_order
    stops = _tab_walk(on)
    parts = [stop["part"] for stop in stops if stop["part"] is not None]
    assert len(set(parts)) >= 2, f"Tab reaches controls in fewer than two parts: {parts}"
    # Focus cycles, so read the cycle from the stop earliest in the parts' order.
    start = min(range(len(parts)), key=lambda index: (order.index(parts[index]), index))
    cycle = parts[start:] + parts[:start]
    indexes = [order.index(part) for part in cycle]
    assert indexes == sorted(indexes), f"Tab reaches the parts' controls in the order {cycle}."


@then("these parts each lie wholly inside the window, and the screen has not been scrolled")
def parts_fit(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    on.evaluate("() => window.scrollTo(0, 0)")
    boxes = part_boxes(on)
    size = window_size(on)
    for name in table_names(context, "part"):
        found = boxes[name]
        assert (
            found["left"] >= 0
            and found["top"] >= 0
            and found["right"] <= size["width"]
            and found["bottom"] <= size["height"]
        ), f"{name!r} does not lie wholly inside the {size} window: {found}."


@then("the parts stand in one column, one above the next in this order")
def one_column(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    names = table_names(context, "part")
    boxes = part_boxes(on)
    for earlier, later in zip(names, names[1:]):
        assert boxes[later]["top"] >= boxes[earlier]["bottom"] - 1, (
            f"{later!r} does not stand below {earlier!r}: {boxes[earlier]} and {boxes[later]}."
        )


@then("every line and control of the parts lies inside the window's width, uncut")
def lines_uncut(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    found = run_js(
        on,
        """
        const wrong = [];
        for (const name of HEADINGS) {
          const section = partNamed(name);
          for (const el of section.querySelectorAll('h1, h2, h3, h4, h5, h6, li, p, button')) {
            if (!drawn(el)) continue;
            const r = el.getBoundingClientRect();
            if (r.left < -0.5 || r.right > innerWidth + 0.5) {
              wrong.push(`${name}: ${el.textContent.trim().slice(0, 60)} spans ${Math.round(r.left)} to ${Math.round(r.right)}`);
            } else if (el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).overflowX !== 'visible') {
              wrong.push(`${name}: ${el.textContent.trim().slice(0, 60)} is cut`);
            }
          }
        }
        return wrong;
        """,
    )
    assert not found, f"Lines or controls lie outside the window's width, or are cut: {found[:10]}"


@then("no part's line or control has anything drawn over it")
def nothing_over_lines(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    found = run_js(
        on,
        """
        const wrong = [];
        for (const name of HEADINGS) {
          const section = partNamed(name);
          for (const el of section.querySelectorAll('h1, h2, h3, h4, h5, h6, li, p, button')) {
            if (!drawn(el)) continue;
            const r = el.getBoundingClientRect();
            const x = r.left + r.width / 2, y = r.top + r.height / 2;
            if (y < 0 || y >= innerHeight || x < 0 || x >= innerWidth) continue;
            if (!inside(el, x, y)) {
              const hit = document.elementFromPoint(x, y);
              wrong.push(`${name}: ${el.textContent.trim().slice(0, 60)} lies under ${hit ? hit.outerHTML.slice(0, 100) : 'nothing'}`);
            }
          }
        }
        return wrong;
        """,
    )
    assert not found, f"Something is drawn over a part's line or control: {found[:10]}"


@then("each control Tab reaches lies wholly inside the window, with nothing drawn over it")
def focused_unobscured(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    size = window_size(on)
    stops = _tab_walk(on)
    assert stops, "Tab reaches no control."
    wrong = []
    for stop in stops:
        found = stop["box"]
        outside = (
            found["left"] < -0.5
            or found["top"] < -0.5
            or found["right"] > size["width"] + 0.5
            or found["bottom"] > size["height"] + 0.5
        )
        if outside:
            wrong.append(f"{stop['html']} lies outside the window: {found}")
        elif stop["covered"]:
            wrong.append(f"{stop['html']} has something drawn over it")
    assert not wrong, f"Focused controls are hidden: {wrong[:10]}"


# ---------------------------------------------------------------------------------------------
# Then — nothing moves


@then("no element has a CSS animation or a CSS transition")
def no_css_motion(context: Context) -> None:
    on = page(context)
    found = on.evaluate(
        """() => {
            const found = [];
            for (const el of document.querySelectorAll('*')) {
              for (const pseudo of [null, '::before', '::after']) {
                const style = getComputedStyle(el, pseudo);
                const animated = style.animationName.split(',').some(name => name.trim() !== 'none');
                const durations = style.transitionDuration.split(',').map(d => parseFloat(d) || 0);
                const transitioned = style.transitionProperty !== 'none' && durations.some(d => d > 0);
                if (animated || transitioned) {
                  found.push(`${el.tagName}${pseudo || ''} ${style.animationName} ${style.transitionProperty} ${style.transitionDuration}`);
                }
              }
            }
            return found;
        }"""
    )
    assert not found, f"Elements carry a CSS animation or transition: {found[:10]}"
    animations = on.evaluate("() => document.getAnimations().length")
    assert animations == 0, f"document.getAnimations() holds {animations} animations."


@then("no part has moved since the pointer started moving")
def parts_still(context: Context) -> None:
    on = page(context)
    now = part_boxes(on)
    assert now == context.parts_before_pointer, (
        f"A part moved with the pointer: from {context.parts_before_pointer} to {now}."
    )
