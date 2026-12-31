"""How the scenarios of a stone's movement watch the scene in every frame the browser draws.

When the step a running change is on changes, the stone of that step moves once while motion runs,
and nothing else in the scene takes part (the change's spec, CP-570 to CP-573). To see that, a
recorder runs inside the page on every animation frame and notes, for each stone, gate and post the
scene draws:

- its body: the box the browser draws for the object and for everything inside it, leaving out any
  object nested inside it, such as the ball on a stone or a lantern at a gate, because those keep
  their own recurring motion (DESIGN.md § Components, *Motion*);
- the colours and the opacity the browser computes for that body.

It notes the scene's own size, where each ball and lantern stands, and it also notes the own words of every line of *Where the project stands*, where the change in flight stands, in the same frame, so that a step can
tell in which frame a line first carried a mark, and, every few frames, the scene's whole geometry
as `features/motion_page.py` reads it, so that the kept steps about the ball's hop and the lanterns'
swing can read it as they read a scene watched from outside.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`), and relies only on the contract `features/steps/scene_and_frame_steps.py`
names for the scene: `data-scene`, `data-scene-object` and `data-scene-for`. It names no module and
no function of ka-desk's code.
"""

from __future__ import annotations

import time

from change_marks import OWN_TEXT_JS, PART_OF_JS, carries_mark
from motion_page import run_js
from playwright.sync_api import Page

STANDS = "Where the project stands"
# How many frames pass between two notes of the scene's whole geometry.
GEOMETRY_EVERY = 6
POLL_SECONDS = 0.2

_RECORD_JS = """
const partOf = """ + PART_OF_JS + """;
const ownText = """ + OWN_TEXT_JS + """;
const bodyOf = (el, origin) => {
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  const paint = [];
  const visit = (node) => {
    const r = node.getBoundingClientRect();
    if (r.width > 0 || r.height > 0) {
      left = Math.min(left, r.left); top = Math.min(top, r.top);
      right = Math.max(right, r.right); bottom = Math.max(bottom, r.bottom);
    }
    const s = getComputedStyle(node);
    paint.push([s.color, s.backgroundColor, s.borderTopColor, s.borderBottomColor, s.fill,
                s.stroke, s.opacity, s.filter, s.backgroundImage, s.boxShadow].join('|'));
    for (const child of node.children) {
      if (!child.hasAttribute('data-scene-object')) visit(child);
    }
  };
  visit(el);
  return {
    box: {left: left - origin.left, top: top - origin.top,
          right: right - origin.left, bottom: bottom - origin.top},
    paint: paint.join(';'),
    opacity: chainOpacity(el),
  };
};
window.__kaDeskStoneFrames = [];
window.__kaDeskStoneStop = false;
const until = performance.now() + argument.seconds * 1000;
let count = 0;
const frame = () => {
  const scene = document.querySelector('[data-scene]');
  const objects = [];
  if (scene) {
    const origin = scene.getBoundingClientRect();
    const kinds = '[data-scene-object="stone"], [data-scene-object="gate"], [data-scene-object="post"]';
    for (const el of scene.querySelectorAll(kinds)) {
      if (!drawn(el)) continue;
      const body = bodyOf(el, origin);
      objects.push({kind: el.getAttribute('data-scene-object'),
                    name: el.getAttribute('data-scene-for'), ...body});
    }
  }
  const marks = [];
  if (scene) {
    const origin = scene.getBoundingClientRect();
    for (const el of scene.querySelectorAll('[data-scene-object="mark"]')) {
      if (!drawn(el)) continue;
      const r = el.getBoundingClientRect();
      marks.push({mark: el.getAttribute('data-scene-mark'), name: el.getAttribute('data-scene-for'),
                  box: {left: r.left - origin.left, top: r.top - origin.top,
                        right: r.right - origin.left, bottom: r.bottom - origin.top}});
    }
  }
  const section = partOf(argument.heading);
  const lines = section ? [...section.querySelectorAll('li')].map(ownText).filter(Boolean) : [];
  const size = scene ? (() => { const r = scene.getBoundingClientRect();
                                 return {width: r.width, height: r.height}; })() : null;
  const entry = {t: performance.now(), size, objects, marks, lines, geometry: null};
  if (count % argument.every === 0) entry.geometry = sceneGeometry();
  count += 1;
  window.__kaDeskStoneFrames.push(entry);
  if (!window.__kaDeskStoneStop && performance.now() < until) requestAnimationFrame(frame);
};
requestAnimationFrame(frame);
return true;
"""


def start_recording(on: Page, seconds: float) -> None:
    run_js(on, _RECORD_JS, {"seconds": seconds, "heading": STANDS, "every": GEOMETRY_EVERY})


def stop_recording(on: Page) -> None:
    on.evaluate("() => { window.__kaDeskStoneStop = true; }")


def recorded_frames(on: Page) -> list[dict]:
    return on.evaluate("() => window.__kaDeskStoneFrames || []")


def recorded_seconds(on: Page) -> float:
    return on.evaluate(
        "() => { const f = window.__kaDeskStoneFrames || [];"
        " return f.length ? (f[f.length - 1].t - f[0].t) / 1000 : 0; }"
    )


def first_marked_frame(frames: list[dict], line: str) -> int | None:
    """The index of the first frame in which a line of *Where the project stands* holding `line` carries a mark."""
    for index, frame in enumerate(frames):
        if any(line in own and carries_mark(own) for own in frame["lines"]):
            return index
    return None


def first_frame_without(frames: list[dict], line: str) -> int | None:
    """The index of the first frame in which no line of *Where the project stands* holds `line`, after a frame
    in which one did."""
    seen = False
    for index, frame in enumerate(frames):
        holds = any(line in own for own in frame["lines"])
        if holds:
            seen = True
        elif seen:
            return index
    return None


def wait_for_frames(on: Page, done, timeout_seconds: float) -> list[dict]:
    """Polls the recording until `done(frames)` holds or the timeout passes, then stops it."""
    deadline = time.monotonic() + timeout_seconds
    while True:
        frames = recorded_frames(on)
        if done(frames) or time.monotonic() >= deadline:
            stop_recording(on)
            return recorded_frames(on)
        time.sleep(POLL_SECONDS)


def stones_named(frame: dict, name: str) -> list[dict]:
    return [item for item in frame["objects"] if item["kind"] == "stone" and item["name"] == name]


def stone_in(frame: dict, name: str, ordinal: int) -> dict | None:
    found = stones_named(frame, name)
    return found[ordinal] if len(found) > ordinal else None


def box_offset(before: dict, after: dict) -> float:
    return max(abs(before[edge] - after[edge]) for edge in ("left", "top", "right", "bottom"))


def place_offset(before: dict, before_size: dict, after: dict, after_size: dict) -> float:
    """How far, in CSS pixels of the later frame, a box stands from where it stood, once each is
    taken as a share of its frame's scene. The scene places its objects in proportion to its own
    size, so a scene that grows or shrinks with the window, as when a scroll bar comes or goes,
    moves no object from its place."""
    width, height = after_size["width"], after_size["height"]
    found = 0.0
    for edge, span, then_span in (("left", width, before_size["width"]), ("right", width, before_size["width"]),
                                  ("top", height, before_size["height"]), ("bottom", height, before_size["height"])):
        found = max(found, abs(after[edge] / span - before[edge] / then_span) * span)
    return found


def object_label(item: dict, ordinal: int) -> str:
    return f"{item['kind']} {item['name']!r}" + (f" (#{ordinal + 1})" if ordinal else "")


def keyed_objects(frame: dict) -> dict[tuple, dict]:
    """Each stone, gate and post of a frame, keyed by its kind, its name and its rank among the
    objects of the same kind and name, in the order the scene holds them."""
    found: dict[tuple, dict] = {}
    seen: dict[tuple, int] = {}
    for item in frame["objects"]:
        base = (item["kind"], item["name"])
        rank = seen.get(base, 0)
        seen[base] = rank + 1
        found[(item["kind"], item["name"], rank)] = item
    return found


def scene_looks(frames: list[dict]) -> list[dict]:
    """The scene's whole geometry, as it was noted every few frames."""
    return [frame["geometry"] for frame in frames if frame.get("geometry")]
