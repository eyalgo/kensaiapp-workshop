"""The parts of the project view, read in every frame the browser draws: where each stands and how
opaque it is, and, when asked, one line of a part. Pointer moves and key presses are noted with
their times, so a step can tell what the screen showed before and after each.

A part's place in a frame is the transform the browser computes for the part's section and for each
element around it, with the transform of each element directly inside the section, and how opaque
it is is the product of the opacity of the section and of each element around it, and of each
element directly inside it. A part is at its resting place when that transform matches the one it
holds once the screen has stood still, and it is fully opaque when that product is 1. Neither
depends on where the layout puts the part, so a reading that lands and lengthens a part does not
count as the part moving. The page is read through the browser way in (`features/ka_desk.py`), and
the measures it shares with the scene's are `features/motion_page.py`'s.
"""

from __future__ import annotations

import time

from motion_page import PART_HEADINGS, POLL_SECONDS, STILL_PX, run_js
from playwright.sync_api import Page

_RECORDER_JS = """
window.__kaDeskFrames = [];
window.__kaDeskPointerMoves = [];
window.__kaDeskKeys = [];
window.__kaDeskLine = null;
if (!window.__kaDeskListening) {
  window.__kaDeskListening = true;
  window.addEventListener('pointermove', () => window.__kaDeskPointerMoves.push(performance.now()), true);
  window.addEventListener('mousemove', () => window.__kaDeskPointerMoves.push(performance.now()), true);
  window.addEventListener('keydown', () => window.__kaDeskKeys.push(performance.now()), true);
}
const until = performance.now() + argument.seconds * 1000;
const lineText = argument.line;
const frame = (t) => {
  const parts = {};
  for (const name of HEADINGS) {
    const section = partNamed(name);
    if (section) parts[name] = partPlace(section);
  }
  let line = null;
  if (lineText) {
    const within = partNamed(argument.within);
    if (within) {
      const walker = document.createTreeWalker(within, NodeFilter.SHOW_TEXT);
      while (walker.nextNode()) {
        const node = walker.currentNode;
        if (!node.textContent.includes(lineText)) continue;
        const el = node.parentElement;
        const r = el.getBoundingClientRect();
        line = {top: r.top, opacity: chainOpacity(el), text: el.textContent};
        break;
      }
    }
  }
  window.__kaDeskFrames.push({t: performance.now(), parts, line});
  if (performance.now() < until) requestAnimationFrame(frame);
};
requestAnimationFrame(frame);
return true;
"""


def start_recording(on: Page, seconds: float, line: str | None = None, within: str | None = None) -> None:
    """Note, in every frame the browser draws for `seconds` seconds, each part's place and
    opacity, and, when `line` is given, the box and opacity of the element in the part headed
    `within` whose text holds `line`. Pointer moves and key presses are noted with their times."""
    run_js(on, _RECORDER_JS, {"seconds": seconds, "line": line, "within": within})


def recording(on: Page) -> dict:
    return on.evaluate(
        "() => ({frames: window.__kaDeskFrames || [], moves: window.__kaDeskPointerMoves || [],"
        " keys: window.__kaDeskKeys || [], now: performance.now()})"
    )


def wait_for_recording(on: Page, seconds: float) -> dict:
    """The recording, once `seconds` seconds of frames have been noted since it started."""
    deadline = time.monotonic() + seconds + 5
    while True:
        found = recording(on)
        frames = found["frames"]
        if frames and frames[-1]["t"] - frames[0]["t"] >= seconds * 1000 - 50:
            return found
        if time.monotonic() >= deadline:
            return found
        time.sleep(POLL_SECONDS)


def part_off_rest(place: dict, rest: dict) -> float:
    """How far, in CSS pixels, a part's place in one frame lies from its resting place."""
    off = max(abs(place["x"] - rest["x"]), abs(place["y"] - rest["y"]), abs(place["z"] - rest["z"]))
    for child, resting in zip(place["children"], rest["children"]):
        off = max(off, abs(child["x"] - resting["x"]), abs(child["y"] - resting["y"]))
    return off


def at_rest(place: dict, rest: dict) -> bool:
    return part_off_rest(place, rest) < STILL_PX and place["opacity"] >= 0.99


def frames_with_every_part(frames: list[dict]) -> list[dict]:
    return [frame for frame in frames if len(frame["parts"]) == len(PART_HEADINGS)]
