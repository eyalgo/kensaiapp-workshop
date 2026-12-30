"""What the scenarios of each stone's words read from ka-desk's page: the words each stone carries,
their colour, their size on the screen, where they lie, and which of their pixels the screen
paints. It defines no step.

Each stone the scene draws carries its own step's name in plain words, written on the stone (the
change's spec, CP-700 to CP-710). The words a step looks for are the names the scripted server
gives, turned into plain words by the spec's own rule (`plain_words` below), or the words the
spec quotes. No step names a sentence of the change's text.

Everything here is read from the page as the browser draws it, through the browser way in
(`features/ka_desk.py`). Beyond the contract `features/steps/scene_and_frame_steps.py` and
`features/approved_scene.py` name for the scene (`data-scene`, `data-scene-object`,
`data-scene-mark` and `data-scene-for`), the reads here rely on one thing more:

1. **A stone's words.** They are the text drawn inside the stone's own element, outside every
   object nested in it, such as its ball. A stone draws no other text.

A read that looks at pixels takes screenshots of the scene with the parts and the header made
invisible for that one look, as `features/approved_scene_page.py`'s `scene_shot` does, and puts
everything back at once. To know which pixels a stone's words cover, it draws the words alone, once
in black and once in white, with the rest of the scene made invisible: a pixel whose colour moves
between the two is a pixel the words' letters cover. To know which of those pixels the screen
paints, it compares the scene drawn with the words and drawn with the words made invisible: a pixel
the letters cover that does not change is hidden, by whatever stands in front of it or by the
stone's own surface. To look at a moment of a ball's hop, it holds every animation of the page
still for the one look and sets each ball's hop to that moment, and lets them all run again after.
None of this changes a word, a box of the parts or a reading.
"""

from __future__ import annotations

import time

from approved_scene import Shot, contrast, wait_until
from playwright.sync_api import Page

# The smallest text size docs/DESIGN.md gives (CP-707).
SMALLEST_TEXT_PX = 11.0
# The contrast UXD UX-A2 asks of text (CP-707).
TEXT_CONTRAST = 4.5
# How far a pixel's colour must move between the words drawn black and drawn white for the words'
# letters to cover it: a third of the way from black to white, summed over red, green and blue.
COVERED = 255
# How far a covered pixel's colour must move between the scene drawn with its words and without them
# for the screen to paint the words there.
PAINTED = 30
# How many moments of a ball's hop a read looks at, spread evenly through one hop.
HOP_MOMENTS = 6
# How long the scene's turn toward a moved pointer is given to settle.
TURN_SETTLE_SECONDS = 1.0
WAIT_MS = 10_000

_JS = r"""
const drawnEl = (el) => {
  const r = el.getBoundingClientRect();
  if (r.width <= 0 || r.height <= 0) return false;
  return el.checkVisibility({opacityProperty: true, visibilityProperty: true});
};
const box = (r) => ({left: r.left, top: r.top, right: r.right, bottom: r.bottom,
                     width: r.width, height: r.height});
const sceneEl = () => document.querySelector('[data-scene]');
const stonesNow = () => {
  const scene = sceneEl();
  if (!scene) return [];
  return [...scene.querySelectorAll('[data-scene-object="stone"]')].filter(drawnEl);
};
const ownTextNodes = (stone) => {
  const nodes = [];
  const walker = document.createTreeWalker(stone, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    if (!n.textContent.trim()) continue;
    const holder = n.parentElement;
    if (!holder || holder.closest('[data-scene-object]') !== stone) continue;
    nodes.push(n);
  }
  return nodes;
};
const holdersOf = (stone) => [...new Set(ownTextNodes(stone).map(n => n.parentElement))];
const allHolders = () => stonesNow().flatMap(holdersOf);
"""

_STONES_JS = _JS + r"""
return stonesNow().map(stone => {
  const nodes = ownTextNodes(stone);
  const letters = [];
  for (const node of nodes) {
    const text = node.textContent;
    for (let i = 0; i < text.length; i++) {
      if (!text[i].trim()) continue;
      const range = document.createRange();
      range.setStart(node, i); range.setEnd(node, i + 1);
      const r = range.getBoundingClientRect();
      if (r.width > 0 && r.height > 0) letters.push({letter: text[i], ...box(r)});
    }
  }
  const holders = holdersOf(stone).map(el => {
    const r = el.getBoundingClientRect();
    const s = getComputedStyle(el);
    const across = el.offsetWidth > 0 ? r.width / el.offsetWidth : 0;
    const down = el.offsetHeight > 0 ? r.height / el.offsetHeight : 0;
    const clipped = [el, ...el.querySelectorAll('*')].some(node => {
      const t = getComputedStyle(node);
      const hides = t.overflowX !== 'visible' || t.overflowY !== 'visible';
      return t.textOverflow === 'ellipsis'
        || (hides && (node.scrollWidth > node.clientWidth + 1 || node.scrollHeight > node.clientHeight + 1));
    });
    return {colour: s.color, fontSize: parseFloat(s.fontSize), screenSize: parseFloat(s.fontSize) * Math.min(across, down),
            clipped, elements: el.querySelectorAll('*').length};
  });
  const ball = [...stone.querySelectorAll('[data-scene-object="mark"][data-scene-mark="ball"]')].some(drawnEl);
  return {
    name: stone.getAttribute('data-scene-for'),
    own: box(stone.getBoundingClientRect()),
    ball,
    words: nodes.map(n => n.textContent).join(' ').replace(/\s+/g, ' ').trim(),
    letters,
    holders,
  };
});
"""

_HOLD_JS = r"""
window.__kaDeskHeld = document.getAnimations().filter(a => a.playState === 'running');
for (const a of window.__kaDeskHeld) a.pause();
return window.__kaDeskHeld.length;
"""

_RELEASE_JS = r"""
for (const a of (window.__kaDeskHeld || [])) a.play();
window.__kaDeskHeld = [];
"""

_HOP_JS = _JS + r"""
const scene = sceneEl();
let set = 0;
for (const a of document.getAnimations()) {
  const target = a.effect && a.effect.target;
  if (!target || !scene || !scene.contains(target)) continue;
  if (!target.closest('[data-scene-object="mark"][data-scene-mark="ball"]')) continue;
  const duration = Number(a.effect.getComputedTiming().duration) || 0;
  a.currentTime = argument * duration;
  set += 1;
}
return set;
"""

_BALL_HOPS_JS = _JS + r"""
const scene = sceneEl();
return document.getAnimations().filter(a => {
  const target = a.effect && a.effect.target;
  return target && scene && scene.contains(target) && a.playState === 'running'
    && target.closest('[data-scene-object="mark"][data-scene-mark="ball"]');
}).length;
"""

# Made invisible or drawn alone for one look, and put back by _PUT_BACK_JS.
_LOOK_JS = _JS + r"""
const saved = [];
const set = (el, prop, value) => {
  saved.push([el, prop, el.style.getPropertyValue(prop), el.style.getPropertyPriority(prop)]);
  el.style.setProperty(prop, value, 'important');
};
const scene = sceneEl();
const holders = allHolders();
const keep = new Set();
for (let n = scene; n; n = n.parentElement) keep.add(n);
for (const ancestor of keep) {
  if (!ancestor.parentElement) continue;
  for (const sibling of ancestor.parentElement.children) if (!keep.has(sibling)) set(sibling, 'visibility', 'hidden');
}
if (argument.words === 'hidden') {
  for (const el of holders) set(el, 'visibility', 'hidden');
} else if (argument.words === 'alone') {
  set(scene, 'visibility', 'hidden');
  for (const el of holders) {
    set(el, 'visibility', 'visible'); set(el, 'color', argument.colour); set(el, '-webkit-text-fill-color', argument.colour);
  }
}
window.__kaDeskLook = saved;
"""

_PUT_BACK_JS = r"""
for (const [el, prop, value, priority] of (window.__kaDeskLook || []).reverse()) {
  if (value) el.style.setProperty(prop, value, priority); else el.style.removeProperty(prop);
}
window.__kaDeskLook = [];
"""


def run(on: Page, body: str, argument: object = None) -> object:
    return on.evaluate("(argument) => {" + body + "}", argument)


def plain_words(name: str) -> str:
    """The spec's rule for a step's plain words (CP-700 and its Locked Answers, Gaps 1 and 2): each
    hyphen made one space, the first character of every run of characters that are not spaces made
    a capital, nothing else changed, and the name as given when that leaves nothing to read."""
    spaced = name.replace("-", " ")
    words = []
    for index, character in enumerate(spaced):
        if character != " " and (index == 0 or spaced[index - 1] == " "):
            words.append(character.upper())
        else:
            words.append(character)
    made = "".join(words)
    return made if made.strip() else name


def stones(on: Page) -> list[dict]:
    """Each stone the scene draws, from near to far, with its words and their letters."""
    found = run(on, _STONES_JS)
    return sorted(found, key=lambda stone: -stone["own"]["bottom"])  # type: ignore[arg-type]


def stones_with_words(on: Page) -> list[dict]:
    """The stones, once every stone the scene draws carries words; fails when one does not within the
    screen's time."""
    wait_until(
        lambda: bool(stones(on)) and all(stone["words"] for stone in stones(on)),
        WAIT_MS,
        lambda: "These stones carry no words: "
        f"{[stone['name'] for stone in stones(on) if not stone['words']] or 'the scene draws no stone'}.",
    )
    return stones(on)


def hold_still(on: Page) -> None:
    run(on, _HOLD_JS)


def let_run(on: Page) -> None:
    run(on, _RELEASE_JS)


def balls_hopping(on: Page) -> int:
    return int(run(on, _BALL_HOPS_JS))  # type: ignore[arg-type]


def set_hop(on: Page, moment: float) -> None:
    run(on, _HOP_JS, moment)


def _settle(on: Page) -> None:
    on.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")


def _shot(on: Page, clip: dict, look: dict) -> Shot:
    run(on, _LOOK_JS, look)
    try:
        _settle(on)
        png = on.screenshot(clip=clip, animations="allow")
    finally:
        run(on, _PUT_BACK_JS)
    _settle(on)
    return Shot(png, clip["x"], clip["y"])


def _clip(on: Page, found: list[dict]) -> dict | None:
    letters = [letter for stone in found for letter in stone["letters"]]
    if not letters:
        return None
    size = on.evaluate("() => ({width: window.innerWidth, height: window.innerHeight})")
    left = max(0, int(min(r["left"] for r in letters)) - 3)
    top = max(0, int(min(r["top"] for r in letters)) - 3)
    right = min(size["width"], int(max(r["right"] for r in letters)) + 4)
    bottom = min(size["height"], int(max(r["bottom"] for r in letters)) + 4)
    if right <= left or bottom <= top:
        return None
    return {"x": left, "y": top, "width": right - left, "height": bottom - top}


def _covered(black: Shot, white: Shot, letter: dict) -> list[tuple[int, int]]:
    pixels = []
    for y in range(int(letter["top"]), int(letter["bottom"]) + 1):
        for x in range(int(letter["left"]), int(letter["right"]) + 1):
            a, b = black.at(x, y), white.at(x, y)
            if a is not None and b is not None and sum(abs(p - q) for p, q in zip(a, b)) >= COVERED:
                pixels.append((x, y))
    return pixels


def rgb_of(css: str) -> tuple[float, ...]:
    inside = css[css.index("(") + 1:css.rindex(")")]
    return tuple(float(part) for part in inside.replace("/", ",").split(",")[:3])


def words_read_whole(on: Page, where: str) -> list[str]:
    """What keeps any stone's words from being read whole as the scene stands now, at every moment of
    a ball's hop when balls hop: each failure named with the stone, its words and `where`."""
    found = stones_with_words(on)
    size = on.evaluate("() => ({width: window.innerWidth, height: window.innerHeight})")
    wrong: list[str] = []
    for stone in found:
        label = f"{where}, the words {stone['words']!r} of the stone {stone['name']!r}"
        own = stone["own"]
        for holder in stone["holders"]:
            if holder["screenSize"] < SMALLEST_TEXT_PX:
                wrong.append(f"{label} are {holder['screenSize']:.1f}px on the screen, under {SMALLEST_TEXT_PX:g}px")
            if holder["clipped"]:
                wrong.append(f"{label} are cut off or replaced by an ellipsis")
        outside_stone = [r["letter"] for r in stone["letters"]
                         if r["left"] < own["left"] - 1 or r["right"] > own["right"] + 1
                         or r["top"] < own["top"] - 1 or r["bottom"] > own["bottom"] + 1]
        if outside_stone:
            wrong.append(f"{label} reach outside their stone at {''.join(outside_stone)!r}")
        outside_window = [r["letter"] for r in stone["letters"]
                          if r["left"] < 0 or r["top"] < 0 or r["right"] > size["width"] or r["bottom"] > size["height"]]
        if outside_window:
            wrong.append(f"{label} reach outside the window at {''.join(outside_window)!r}")
    clip = _clip(on, found)
    if clip is None:
        return wrong + [f"{where}, no letter of any stone's words lies inside the window"]
    hopping = balls_hopping(on) > 0
    hold_still(on)
    try:
        black = _shot(on, clip, {"words": "alone", "colour": "rgb(0, 0, 0)"})
        white = _shot(on, clip, {"words": "alone", "colour": "rgb(255, 255, 255)"})
        covered = {id(stone): [p for letter in stone["letters"] for p in _covered(black, white, letter)]
                   for stone in found}
        moments = [n / HOP_MOMENTS for n in range(HOP_MOMENTS)] if hopping else [None]
        for moment in moments:
            if moment is not None:
                set_hop(on, moment)
            shown = _shot(on, clip, {"words": "shown"})
            hidden = _shot(on, clip, {"words": "hidden"})
            when = where if moment is None else f"{where}, {moment:.2f} of the way through the hop"
            for stone in found:
                pixels = covered[id(stone)]
                label = f"{when}, the words {stone['words']!r} of the stone {stone['name']!r}"
                if not pixels:
                    wrong.append(f"{label} cover no pixel of the screen")
                    continue
                colour = rgb_of(stone["holders"][0]["colour"]) if stone["holders"] else (0.0, 0.0, 0.0)
                unpainted, weak = 0, []
                for x, y in pixels:
                    with_words, without = shown.at(x, y), hidden.at(x, y)
                    if with_words is None or without is None:
                        continue
                    if sum(abs(p - q) for p, q in zip(with_words, without)) < PAINTED:
                        unpainted += 1
                    held = contrast(colour, without)
                    if held < TEXT_CONTRAST:
                        weak.append(round(held, 2))
                if unpainted:
                    wrong.append(f"{label} are not painted at {unpainted} of the {len(pixels)} pixels their letters cover")
                if weak:
                    wrong.append(f"{label} hold under {TEXT_CONTRAST:g} to 1 against what lies behind them at "
                                 f"{len(weak)} of {len(pixels)} pixels, down to {min(weak)} to 1")
    finally:
        let_run(on)
    return wrong


def corner_points(on: Page) -> list[tuple[str, tuple[float, float]]]:
    size = on.evaluate("() => ({width: window.innerWidth, height: window.innerHeight})")
    w, h = size["width"], size["height"]
    return [("with the pointer at the top-left corner", (1.0, 1.0)),
            ("with the pointer at the top-right corner", (w - 2.0, 1.0)),
            ("with the pointer at the bottom-left corner", (1.0, h - 2.0)),
            ("with the pointer at the bottom-right corner", (w - 2.0, h - 2.0))]


def move_pointer(on: Page, point: tuple[float, float]) -> None:
    on.mouse.move(point[0], point[1], steps=6)
    time.sleep(TURN_SETTLE_SECONDS)
