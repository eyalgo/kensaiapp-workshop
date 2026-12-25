"""What the motion scenarios measure on ka-desk's page: where the scene's objects stand and whether
they move, how far the scene is turned, the "Pause motion" control and the words beside it, and,
the words on the screen.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`). It names no module and no function of ka-desk's code.

What these scenarios rely on, beyond what `features/steps/scene_and_frame_steps.py` already names
for the scene — the contract the design makes testable through the browser way in:

1. **No clouds.** The scene draws no cloud (DESIGN.md RN-14), so no element of it carries
   `data-scene-object` with the value `cloud`.
2. **Lanterns and the running ball.** Each is a mark: an element inside the scene that carries
   `data-scene-object` with the value `mark`, and also `data-scene-mark`, whose value is `lantern`
   or `ball`. Its `data-scene-for` is the name, exactly as the server gives it, of the station whose
   gate the lantern hangs at, or of the step whose stone the ball stands on. Everything a lantern or
   a ball draws lies inside the element that carries it.
3. **The pause control.** It is a button in the header (the page's banner) whose accessible name
   holds "Pause motion". Its pressed state is its `aria-pressed`. The words "Motion paused" and
   "Motion reduced by macOS" are words of the header while they stand beside it.

Where an object stands is the box the browser draws for it and for everything inside it, taken
together, measured from the scene's own top left corner, so that a header that wraps differently
does not count as the scene moving. An object moves when that box, or a transform the browser
computes for anything inside it, changes.

How far the scene is turned is read from the sky, the horizon and the water: for each, every
transform the browser computes for it and for each element around it, taken together, compared with
the same taken together before the pointer has moved. The turn added between the two is read as the
direction the face of the unturned pose points once it is applied. So the turn reads the same
whichever of these the scene turns and whichever it keeps still, and a plane drawn tilted, as the
water is, reads the turn added to it rather than its own tilt.

How the parts are read frame by frame is `features/motion_frames.py`'s.
"""

from __future__ import annotations

import math
import time
from collections.abc import Callable

from playwright.sync_api import Locator, Page

PART_HEADINGS = (
    "What waits on you",
    "Running now",
    "Where the project stands",
    "Seeds not yet picked",
    "Walked so far",
)
PAUSE_MOTION = "Pause motion"
MOTION_PAUSED = "Motion paused"
MOTION_REDUCED = "Motion reduced by macOS"

POLL_SECONDS = 0.1
# A box or a transform that changes by less than this many CSS pixels has not moved.
STILL_PX = 0.5
# The design's largest pointer turn, on either axis (DESIGN.md § Elevation & Depth, Pointer turn),
# with half a degree for rounding.
MAX_TURN_DEGREES = 7.5
# A face that turns by less than this has not turned.
TURNED_DEGREES = 1.0


def wait_until(check: Callable[[], bool], timeout_ms: int, failure: Callable[[], str]) -> None:
    deadline = time.monotonic() + timeout_ms / 1000
    while True:
        if check():
            return
        if time.monotonic() >= deadline:
            raise AssertionError(failure())
        time.sleep(POLL_SECONDS)


_COMMON_JS = r"""
const drawn = (el) => {
  const r = el.getBoundingClientRect();
  if (r.width <= 0 || r.height <= 0) return false;
  return el.checkVisibility({opacityProperty: true, visibilityProperty: true});
};
const translateOf = (value) => {
  if (!value || value === 'none') return '';
  const t = value.trim().split(/\s+/);
  return `translate3d(${t[0]}, ${t[1] ?? '0px'}, ${t[2] ?? '0px'})`;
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
  const translate = translateOf(style.translate);
  if (translate) m = m.multiply(new DOMMatrix(translate));
  const rotate = rotateOf(style.rotate);
  if (rotate) m = m.multiply(new DOMMatrix(rotate));
  const scale = scaleOf(style.scale);
  if (scale) m = m.multiply(new DOMMatrix(scale));
  if (style.transform && style.transform !== 'none') m = m.multiply(new DOMMatrix(style.transform));
  return m;
};
const chainMatrix = (el) => {
  let m = ownMatrix(el);
  for (let node = el.parentElement; node; node = node.parentElement) m = ownMatrix(node).multiply(m);
  return m;
};
const chainOpacity = (el) => {
  let o = 1;
  for (let node = el; node; node = node.parentElement) o *= parseFloat(getComputedStyle(node).opacity);
  return o;
};
const facing = (el) => {
  const n = chainMatrix(el).transformPoint(new DOMPoint(0, 0, 1, 0));
  const length = Math.hypot(n.x, n.y, n.z) || 1;
  return {x: n.x / length, y: n.y / length, z: n.z / length};
};
const HEADINGS = %HEADINGS%;
const partNamed = (name) => {
  for (const heading of document.querySelectorAll('h1, h2, h3, h4, h5, h6, [role=heading]')) {
    if (heading.textContent.trim() !== name) continue;
    const section = heading.closest('section');
    if (section) return section;
  }
  return null;
};
const partPlace = (section) => {
  const m = chainMatrix(section);
  const place = {x: m.m41, y: m.m42, z: m.m43, opacity: chainOpacity(section), children: []};
  for (const child of section.children) {
    const c = ownMatrix(child);
    place.children.push({x: c.m41, y: c.m42, opacity: parseFloat(getComputedStyle(child).opacity)});
    place.opacity = Math.min(place.opacity, chainOpacity(section) * parseFloat(getComputedStyle(child).opacity));
  }
  return place;
};
const sceneGeometry = () => {
  const scene = document.querySelector('[data-scene]');
  if (!scene) return null;
  const origin = scene.getBoundingClientRect();
  const objects = [];
  for (const el of scene.querySelectorAll('[data-scene-object]')) {
    if (!drawn(el)) continue;
    let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
    const transforms = [];
    for (const node of [el, ...el.querySelectorAll('*')]) {
      const r = node.getBoundingClientRect();
      if (r.width > 0 || r.height > 0) {
        left = Math.min(left, r.left); top = Math.min(top, r.top);
        right = Math.max(right, r.right); bottom = Math.max(bottom, r.bottom);
      }
      const style = getComputedStyle(node);
      transforms.push(`${style.transform}|${style.translate}|${style.rotate}|${style.scale}`);
    }
    objects.push({
      kind: el.getAttribute('data-scene-object'),
      mark: el.getAttribute('data-scene-mark'),
      name: el.getAttribute('data-scene-for'),
      own: (() => { const r = el.getBoundingClientRect();
                    return {left: r.left - origin.left, top: r.top - origin.top,
                            right: r.right - origin.left, bottom: r.bottom - origin.top}; })(),
      box: {left: left - origin.left, top: top - origin.top,
            right: right - origin.left, bottom: bottom - origin.top},
      transforms: transforms.join(';'),
    });
  }
  return {objects, running: document.getAnimations().filter(a => a.playState === 'running').length};
};
""".replace("%HEADINGS%", repr(list(PART_HEADINGS)).replace("'", '"'))


def run_js(on: Page, body: str, argument: object = None) -> object:
    return on.evaluate("(argument) => {" + _COMMON_JS + body + "}", argument)


# ---------------------------------------------------------------------------------------------
# The scene's geometry


def scene_geometry(on: Page) -> dict | None:
    return run_js(on, "return sceneGeometry();")  # type: ignore[return-value]


def objects_of(geometry: dict | None, kind: str, mark: str | None = None) -> list[dict]:
    if geometry is None:
        return []
    return [
        item
        for item in geometry["objects"]
        if item["kind"] == kind and (mark is None or item["mark"] == mark)
    ]


def _key(item: dict) -> tuple:
    return (item["kind"], item["mark"] or "", item["name"] or "")


def _keyed(geometry: dict) -> dict[tuple, list[dict]]:
    found: dict[tuple, list[dict]] = {}
    for item in geometry["objects"]:
        found.setdefault(_key(item), []).append(item)
    return found


def box_moved(before: dict, after: dict, by: float = STILL_PX) -> float:
    """How far, in CSS pixels, the furthest edge of a box moved, or 0 when none moved by `by`."""
    moved = max(abs(before[edge] - after[edge]) for edge in ("left", "top", "right", "bottom"))
    return moved if moved >= by else 0.0


def moved_objects(before: dict, after: dict) -> list[str]:
    """Each object of the scene that moved between two looks: its box changed, or a transform
    computed for anything inside it changed."""
    moved = []
    previous = _keyed(before)
    for key, items in _keyed(after).items():
        earlier = previous.get(key, [])
        for index, item in enumerate(items):
            if index >= len(earlier):
                continue
            then = earlier[index]
            if box_moved(then["box"], item["box"]) or then["transforms"] != item["transforms"]:
                moved.append(f"{key[0]} {key[1]} {key[2]}".strip())
    return moved


def differs_from_rest(rest: dict, now: dict, tolerance: float = 1.0) -> list[str]:
    """Each object whose box stands more than `tolerance` CSS pixels from its noted resting box,
    and each object the scene draws in one look and not the other."""
    wrong = []
    resting = _keyed(rest)
    current = _keyed(now)
    for key in sorted(set(resting) | set(current)):
        a, b = resting.get(key, []), current.get(key, [])
        if len(a) != len(b):
            wrong.append(f"{key}: {len(a)} drawn at rest, {len(b)} drawn now")
            continue
        for then, item in zip(
            sorted(a, key=lambda i: (i["box"]["left"], i["box"]["top"])),
            sorted(b, key=lambda i: (i["box"]["left"], i["box"]["top"])),
        ):
            moved = max(abs(then["box"][e] - item["box"][e]) for e in ("left", "top", "right", "bottom"))
            if moved > tolerance:
                wrong.append(f"{key}: {moved:.1f} CSS pixels from its resting box")
    return wrong


def watch_scene(on: Page, seconds: float, every: float = 0.1) -> list[dict]:
    """The scene's geometry, looked at every `every` seconds for `seconds` seconds."""
    looks = []
    deadline = time.monotonic() + seconds
    while True:
        geometry = scene_geometry(on)
        assert geometry is not None, "No scene is drawn."
        looks.append(geometry)
        if time.monotonic() >= deadline:
            return looks
        time.sleep(every)


# ---------------------------------------------------------------------------------------------
# The scene's turn


def scene_facings(on: Page) -> dict[str, list[float]]:
    """For the sky, the horizon and the water, every transform the browser computes for each and
    for each element around it, taken together, as a 4 by 4 matrix in column-major order."""
    return run_js(  # type: ignore[return-value]
        on,
        """
        const scene = document.querySelector('[data-scene]');
        const found = {};
        if (!scene) return found;
        for (const kind of ['sky', 'horizon', 'water']) {
          const el = scene.querySelector(`[data-scene-object="${kind}"]`);
          if (el) found[kind] = Array.from(chainMatrix(el).toFloat64Array());
        }
        return found;
        """,
    )


def _times(matrix: list[float], vector: list[float]) -> list[float]:
    """A column-major 4 by 4 matrix times a column vector."""
    return [sum(matrix[col * 4 + row] * vector[col] for col in range(4)) for row in range(4)]


def _solve(matrix: list[float], vector: list[float]) -> list[float]:
    """The column vector v for which the column-major 4 by 4 matrix times v is `vector`."""
    rows = [[matrix[col * 4 + row] for col in range(4)] + [vector[row]] for row in range(4)]
    for col in range(4):
        pivot = max(range(col, 4), key=lambda r: abs(rows[r][col]))
        rows[col], rows[pivot] = rows[pivot], rows[col]
        lead = rows[col][col]
        assert abs(lead) > 1e-12, "A transform of the scene cannot be undone, so its turn cannot be read."
        rows[col] = [value / lead for value in rows[col]]
        for r in range(4):
            if r != col and rows[r][col] != 0:
                factor = rows[r][col]
                rows[r] = [a - factor * b for a, b in zip(rows[r], rows[col])]
    return [rows[r][4] for r in range(4)]


def _turn(rest: list[float], now: list[float]) -> tuple[float, float]:
    """The turn added between two poses, about the vertical axis and about the horizontal one, in
    degrees: the direction straight out of the screen, carried through `now` after `rest` is undone."""
    x, y, z, _w = _times(now, _solve(rest, [0.0, 0.0, 1.0, 0.0]))
    return math.degrees(math.atan2(x, z)), math.degrees(math.atan2(y, z))


def turn_from(rest: dict[str, list[float]], now: dict[str, list[float]]) -> dict[str, tuple[float, float]]:
    """For the sky, the horizon and the water, how far each has turned from its unturned pose,
    about the vertical axis and about the horizontal one, in degrees."""
    return {kind: _turn(rest[kind], matrix) for kind, matrix in now.items() if kind in rest}


# ---------------------------------------------------------------------------------------------
# The pause control and the words beside it


def banner(on: Page) -> Locator:
    return on.get_by_role("banner").first


def pause_control(on: Page) -> Locator:
    return banner(on).get_by_role("button", name=PAUSE_MOTION)


def pause_state(on: Page) -> dict:
    """The pause control as the page holds it, and the header's words."""
    return on.evaluate(
        """(label) => {
            const header = document.querySelector('header, [role=banner]');
            if (!header) return {found: 0, words: ''};
            const name = (el) => (el.getAttribute('aria-label')
              || (el.getAttribute('aria-labelledby') || '').split(/\\s+/).filter(Boolean)
                   .map(id => (document.getElementById(id) || {}).textContent || '').join(' ')
              || el.innerText || el.textContent || '').trim();
            const controls = [...header.querySelectorAll('button, [role=button]')]
              .filter(el => name(el).includes(label));
            const words = header.innerText;
            if (controls.length !== 1) return {found: controls.length, words};
            const el = controls[0];
            const r = el.getBoundingClientRect();
            return {found: 1, words, pressed: el.getAttribute('aria-pressed'),
                    visible: (el.innerText || el.textContent || '').trim(),
                    box: {left: r.left, top: r.top, right: r.right, bottom: r.bottom,
                          width: r.width, height: r.height}};
        }""",
        PAUSE_MOTION,
    )


def words_on_screen(on: Page) -> str:
    return " ".join(on.locator("body").inner_text().split())
