"""How the scenarios read the header's ground and the plates its words and controls stand on.

The header is the page's banner: the element `header`, or the one with the role `banner`. What a
step reads of it is what the browser draws, through the browser way in (`features/ka_desk.py`), and
it names no module and no function of ka-desk's code.

- **A ground.** An element draws a ground when its computed background colour is not fully
  transparent, or it draws a background image. An element that draws neither draws no ground.
- **A plate.** An element inside the header, other than the header itself, whose background colour
  is fully opaque and which draws a solid ink (#15171A) border on all four sides, 1.5px wide as the
  window draws it: between 1 and 2 CSS pixels, so that the browser's rounding of 1.5px to whole
  device pixels is not mistaken for another width. A chip and a button are plates.
- **The ground a word stands on.** For a piece of text, the nearest element around it, its own
  element included, that draws a ground.
- **A header text.** Every piece of text the header draws that a person can see: its box, as the
  browser lays the text out, is more than 1 CSS pixel wide and tall, and its element is visible.

The words a step names are the header's own, which the change keeps: "KensaiApp", the instance's
and the project's names, the state words, "Old", "Pause motion", "Motion paused" and "Motion
reduced by macOS".
"""

from __future__ import annotations

import time

from behave.runner import Context
from playwright.sync_api import Locator, Page

INK = (21, 23, 26)
PALETTE = {
    "ink": (21, 23, 26),
    "paper": (251, 251, 246),
    "white": (255, 255, 255),
    "muted": (77, 82, 88),
    "primary": (31, 63, 209),
    "waiting": (210, 51, 15),
    "sky": (220, 229, 251),
    "finish": (255, 200, 61),
}

COMMON_JS = r"""
const INK = [21, 23, 26];
const colourOf = (value) => {
  const m = /rgba?\(([^)]+)\)/.exec(value || '');
  if (!m) return null;
  const p = m[1].split(/[\s,\/]+/).filter(Boolean).map(Number);
  return {r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1};
};
const sameColour = (c, rgb, by = 1) =>
  !!c && Math.abs(c.r - rgb[0]) <= by && Math.abs(c.g - rgb[1]) <= by && Math.abs(c.b - rgb[2]) <= by;
const header = () => document.querySelector('header, [role=banner]');
const drawsGround = (el) => {
  const style = getComputedStyle(el);
  const c = colourOf(style.backgroundColor);
  return (!!c && c.a > 0) || (style.backgroundImage && style.backgroundImage !== 'none');
};
const isPlate = (el) => {
  const h = header();
  if (!h || el === h || !h.contains(el)) return false;
  const style = getComputedStyle(el);
  const c = colourOf(style.backgroundColor);
  if (!c || c.a < 0.999) return false;
  for (const side of ['Top', 'Right', 'Bottom', 'Left']) {
    if (style[`border${side}Style`] !== 'solid') return false;
    const width = parseFloat(style[`border${side}Width`]);
    if (!(width >= 1 && width <= 2)) return false;
    if (!sameColour(colourOf(style[`border${side}Color`]), INK)) return false;
  }
  return true;
};
const groundOf = (el) => {
  for (let node = el; node && node.nodeType === 1; node = node.parentElement) {
    if (drawsGround(node)) return node;
  }
  return null;
};
const plateAround = (el) => {
  for (let node = el; node && node !== header(); node = node.parentElement) {
    if (isPlate(node)) return node;
  }
  return null;
};
const rect = (r) => ({left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height});
const describe = (el) => {
  if (!el) return 'nothing';
  const words = (el.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 40);
  return `<${el.tagName.toLowerCase()}${el.className ? ' class="' + el.className + '"' : ''}> "${words}"`;
};
const visibleText = (node) => {
  const el = node.parentElement;
  if (!el || !el.checkVisibility({opacityProperty: true, visibilityProperty: true})) return null;
  const range = document.createRange();
  range.selectNodeContents(node);
  const r = range.getBoundingClientRect();
  if (r.width <= 1 || r.height <= 1) return null;
  return {el, rect: rect(r), rects: [...range.getClientRects()].map(rect), text: node.textContent.replace(/\s+/g, ' ').trim()};
};
const headerTexts = () => {
  const h = header();
  if (!h) return [];
  const found = [];
  const walker = document.createTreeWalker(h, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    if (!node.textContent.trim()) continue;
    const seen = visibleText(node);
    if (seen) found.push(seen);
  }
  return found;
};
const textOf = (el) => (el.textContent || '').replace(/\s+/g, ' ').trim();
const textElement = (words) => {
  const h = header();
  if (!h) return null;
  const holding = [...h.querySelectorAll('*')].filter((el) => textOf(el) === words
    && el.checkVisibility({opacityProperty: true, visibilityProperty: true}));
  return holding.find((el) => ![...el.children].some((c) => textOf(c) === words)) || null;
};
const wordsBox = (el) => {
  const range = document.createRange();
  range.selectNodeContents(el);
  return rect(range.getBoundingClientRect());
};
const inside = (inner, outer, by = 0.5) =>
  inner.left >= outer.left - by && inner.right <= outer.right + by
  && inner.top >= outer.top - by && inner.bottom <= outer.bottom + by;
"""


def run_js(on: Page, body: str, argument: object = None) -> object:
    return on.evaluate("(argument) => {" + COMMON_JS + body + "}", argument)


def header_offences(on: Page) -> list[str]:
    """Every element of the header that draws a ground and is not a plate, the header included."""
    return run_js(  # type: ignore[return-value]
        on,
        """
        const h = header();
        if (!h) return ['the page has no header'];
        const wrong = [];
        for (const el of [h, ...h.querySelectorAll('*')]) {
          if (isPlate(el) || !drawsGround(el)) continue;
          if (!el.checkVisibility({opacityProperty: true, visibilityProperty: true})) continue;
          const r = el.getBoundingClientRect();
          if (r.width <= 0 || r.height <= 0) continue;
          wrong.push(`${describe(el)} draws ${getComputedStyle(el).backgroundColor}`);
        }
        for (const el of [h, ...h.querySelectorAll('*')]) {
          if (plateAround(el)) continue;
          for (const pseudo of ['::before', '::after']) {
            const style = getComputedStyle(el, pseudo);
            if (!style.content || style.content === 'none' || style.content === 'normal') continue;
            const c = colourOf(style.backgroundColor);
            if ((c && c.a > 0) || (style.backgroundImage && style.backgroundImage !== 'none')) {
              wrong.push(`the ${pseudo} of ${describe(el)} draws ${style.backgroundColor}`);
            }
          }
        }
        return wrong;
        """,
    )


def words_off_plates(on: Page) -> list[str]:
    """Every header text whose ground is not a plate inside the header, and every character the
    header draws outside its plates through a ::before or ::after."""
    return run_js(  # type: ignore[return-value]
        on,
        """
        const h = header();
        if (!h) return ['the page has no header'];
        const wrong = [];
        const texts = headerTexts();
        if (!texts.length) wrong.push('the header draws no words');
        for (const t of texts) {
          const ground = groundOf(t.el);
          if (!ground || !isPlate(ground)) wrong.push(`"${t.text}" stands on ${describe(ground)}, not on a plate`);
        }
        for (const el of [h, ...h.querySelectorAll('*')]) {
          if (plateAround(el)) continue;
          for (const pseudo of ['::before', '::after']) {
            const content = getComputedStyle(el, pseudo).content;
            if (content && content !== 'none' && content !== 'normal' && content !== '""') {
              wrong.push(`${describe(el)} draws ${content} in its ${pseudo}, outside every plate`);
            }
          }
        }
        return wrong;
        """,
    )


def plate_of(on: Page, words: str) -> dict | None:
    """The plate the header's words stand on, as the browser draws it, or None with the reason."""
    return run_js(  # type: ignore[return-value]
        on,
        """
        const el = textElement(argument);
        if (!el) return {missing: `the header shows no "${argument}"`};
        const ground = groundOf(el);
        if (!ground || !isPlate(ground)) return {missing: `"${argument}" stands on ${describe(ground)}, not on a plate`};
        const g = getComputedStyle(ground);
        const w = getComputedStyle(el);
        const box = rect(ground.getBoundingClientRect());
        return {
          words: textOf(ground),
          box,
          ground: colourOf(g.backgroundColor),
          colour: colourOf(w.color),
          family: w.fontFamily,
          size: parseFloat(w.fontSize),
          weight: Number(w.fontWeight),
          lineHeight: parseFloat(w.lineHeight),
          radius: ['borderTopLeftRadius', 'borderTopRightRadius', 'borderBottomRightRadius', 'borderBottomLeftRadius']
            .map((k) => parseFloat(g[k])),
          padding: ['paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft'].map((k) => parseFloat(g[k])),
          shadow: g.boxShadow,
          wordsInside: inside(wordsBox(el), box),
        };
        """,
        words,
    )


def first_family(family: str) -> str:
    return family.split(",")[0].strip().strip("\"'")


def same(colour: dict | None, name: str, by: int = 1) -> bool:
    if colour is None:
        return False
    r, g, b = PALETTE[name]
    return abs(colour["r"] - r) <= by and abs(colour["g"] - g) <= by and abs(colour["b"] - b) <= by


def colour_text(colour: dict | None) -> str:
    if colour is None:
        return "no colour"
    return f"rgb({colour['r']:g}, {colour['g']:g}, {colour['b']:g})"


# ---------------------------------------------------------------------------------------------
# What every header step shares

SCREEN_TIMEOUT_MS = 60_000
SETTLE_SECONDS = 0.5
PAUSE_MOTION = "Pause motion"

# The header's change mark, found by its shape alone, as `features/header_marks.py` finds it: the
# smallest element of the header whose words end with a word, " · " and an age.
MARK_JS = """
const textJoined = (el) => {
  const pieces = [];
  const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) pieces.push(walker.currentNode.textContent);
  return pieces.join(' ').replace(/\\s+/g, ' ').trim();
};
const shape = new RegExp('\\\\p{L}+ · ' + argument.age + '(?![\\\\p{L}\\\\p{N}_.])', 'u');
const markIn = (h) => {
  if (!h) return null;
  const holds = (el) => shape.test(textJoined(el));
  return [...h.querySelectorAll('*')].find((el) => holds(el) && ![...el.children].some(holds)) || null;
};
"""


def page(context: Context) -> Page:
    desk = getattr(context, "desk", None)
    assert desk is not None and desk.page is not None, "ka-desk is not open."
    return desk.page


def window_size(on: Page) -> dict:
    return on.evaluate("() => ({width: innerWidth, height: innerHeight})")


def banner(on: Page) -> Locator:
    return on.get_by_role("banner").first


def header_button(on: Page, name: str) -> Locator:
    return banner(on).get_by_role("button", name=name, exact=True).first


def wait_for_plate(on: Page, words: str) -> dict:
    """The plate the header's words stand on, once the header shows them; fails with the reason
    when they stand on none."""
    found: dict | None = None
    deadline = time.monotonic() + SCREEN_TIMEOUT_MS / 1000
    while True:
        found = plate_of(on, words)
        shown = found is not None and not str(found.get("missing", "")).startswith("the header shows no")
        if shown or time.monotonic() >= deadline:
            break
        time.sleep(0.2)
    assert found is not None and "missing" not in found, (found or {}).get("missing", f'no "{words}"')
    return found


def chip_faults(found: dict, words: str, ground: str, colour: str, weight: int | None) -> list[str]:
    """Each way the plate `found` is not a chip of `words` alone, with the ground, the words'
    colour and weight named, the 12px Inter type, 3px by 9px padding and a pill's ends."""
    wrong = []
    if found["words"] != words:
        wrong.append(f'its chip holds "{found["words"]}", not "{words}" alone')
    if not same(found["ground"], ground):
        wrong.append(f"its ground is {colour_text(found['ground'])}, not {ground}")
    if not same(found["colour"], colour):
        wrong.append(f"its words are {colour_text(found['colour'])}, not {colour}")
    if weight is not None and found["weight"] != weight:
        wrong.append(f"its words are at weight {found['weight']}, not {weight}")
    if abs(found["size"] - 12) > 0.1:
        wrong.append(f"its words are {found['size']}px, not 12px")
    if first_family(found["family"]) != "Inter":
        wrong.append(f"its type is {found['family']}, not Inter's stack")
    top, right, bottom, left = found["padding"]
    if abs(top - 3) > 0.1 or abs(bottom - 3) > 0.1 or abs(left - 9) > 0.1 or abs(right - 9) > 0.1:
        wrong.append(f"its padding is {found['padding']}, not 3px by 9px")
    if min(found["radius"]) < found["box"]["height"] / 2 - 0.5:
        wrong.append(f"its corners are {found['radius']}, not a pill's on a box {found['box']['height']}px tall")
    if not found["wordsInside"]:
        wrong.append("its words run outside it")
    return wrong
