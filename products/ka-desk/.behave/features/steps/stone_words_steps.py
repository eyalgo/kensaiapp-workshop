"""The steps that read the words each stone carries: which words, in which colour, whether every one
can be read whole, where they lie while their stone moves, and what the gate, the panels and the
scene's other words keep (the change's spec, CP-700 to CP-712).

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). What a step reads, and the contract it relies on, are
`features/stone_words.py`'s. The words a step looks for are the names the scripted server gives, or
the words the spec quotes. No step names a sentence of the change's text.
"""

from __future__ import annotations

import time

from approved_scene import PRIMARY, REFERENCE_GATE, REFERENCE_PLANE, REFERENCE_POSTS, WHITE, wait_until
from approved_scene_measures import PLACE_TOLERANCE, the_objects
from approved_scene_page import plane_places, run_js
from behave import then, when
from behave.runner import Context
from motion_context import page
from stone_words import (
    _JS,
    corner_points,
    move_pointer,
    plain_words,
    rgb_of,
    run,
    stones,
    stones_with_words,
    words_read_whole,
)

WAIT_MS = 10_000
WATCH_SECONDS = 4.0
HEADINGS = ("What waits on you", "Running now", "Where the project stands", "Seeds not yet picked", "Walked so far")
AUDIT = "audit"
AUDIT_PREFIX = "audit-development-"
IDENTIFIED = "Identified as "


def _table(context: Context) -> list[tuple[str, str]]:
    assert context.table is not None
    return [(row["name"], row["words"]) for row in context.table]


# ---------------------------------------------------------------------------------------------
# Then — the words each stone carries


@then("the stones carry these words, from near to far")
def stones_carry_words(context: Context) -> None:
    want = _table(context)
    on = page(context)

    def found() -> list[tuple[str, str]]:
        return [(stone["name"], stone["words"]) for stone in stones(on)]

    wait_until(
        lambda: found() == want,
        WAIT_MS,
        lambda: f"From near to far the stones and their words are {found()}, not {want}.",
    )


@then("the words on every done stone are white, and the words on every running stone are the design's blue")
def words_colours(context: Context) -> None:
    on = page(context)
    found = stones_with_words(on)
    wrong = []
    for stone in found:
        want = PRIMARY if stone["ball"] else WHITE
        kind = "running" if stone["ball"] else "done"
        for holder in stone["holders"]:
            got = rgb_of(holder["colour"])
            if any(abs(a - b) > 2 for a, b in zip(got, want)):
                wrong.append(f"the words {stone['words']!r} on the {kind} stone {stone['name']!r} are {holder['colour']}")
    assert not wrong, f"Not every stone's words are white when done and the design's blue when running: {wrong}"


@then('the stone of "{name}" carries the words "{words}" as text, and they add no element to the page')
def words_as_text(context: Context, name: str, words: str) -> None:
    on = page(context)

    def look() -> str | None:
        mine = [stone for stone in stones(on) if stone["name"] == name]
        if len(mine) != 1:
            return f"The scene draws {len(mine)} stones for {name!r}."
        if mine[0]["words"] != " ".join(words.split()):
            return f"The stone of {name!r} carries the words {mine[0]['words']!r}, not {words!r}."
        added = sum(holder["elements"] for holder in mine[0]["holders"])
        if added:
            return f"The words of the stone of {name!r} hold {added} elements."
        return None

    wait_until(lambda: look() is None, WAIT_MS, lambda: look() or "")


# ---------------------------------------------------------------------------------------------
# Then — every word can be read whole


@then("every stone's words are painted whole at every moment of every ball's hop, inside their stone, "
      "at least 11px on the screen and at least 4.5 to 1 against what lies behind them")
def words_whole_at_rest(context: Context) -> None:
    on = page(context)
    time.sleep(1.0)
    wrong = words_read_whole(on, "with the pointer still")
    assert not wrong, f"Not every stone's words can be read whole: {wrong[:8]}"


@then("at each corner of the window the owner moves the pointer to, every stone's words are painted whole "
      "at every moment of every ball's hop, inside their stone, at least 11px on the screen and at least "
      "4.5 to 1 against what lies behind them")
def words_whole_at_corners(context: Context) -> None:
    on = page(context)
    wrong: list[str] = []
    for where, point in corner_points(on):
        move_pointer(on, point)
        wrong += words_read_whole(on, where)
    assert not wrong, f"Not every stone's words can be read whole while the scene turns: {wrong[:8]}"


# ---------------------------------------------------------------------------------------------
# When and Then — the words while their stone moves


_WATCH_JS = _JS + r"""
window.__kaDeskWordFrames = [];
const until = performance.now() + argument * 1000;
const frame = () => {
  const noted = [];
  for (const stone of stonesNow()) {
    let l = Infinity, t = Infinity, r = -Infinity, b = -Infinity;
    let words = '';
    for (const node of ownTextNodes(stone)) {
      words += node.textContent;
      const range = document.createRange();
      range.selectNodeContents(node);
      for (const q of range.getClientRects()) {
        if (q.width <= 0 || q.height <= 0) continue;
        l = Math.min(l, q.left); t = Math.min(t, q.top); r = Math.max(r, q.right); b = Math.max(b, q.bottom);
      }
    }
    const own = stone.getBoundingClientRect();
    noted.push({name: stone.getAttribute('data-scene-for'), words: words.replace(/\s+/g, ' ').trim(),
                own: {left: own.left, top: own.top, right: own.right, bottom: own.bottom},
                box: l === Infinity ? null : {left: l, top: t, right: r, bottom: b}});
  }
  window.__kaDeskWordFrames.push(noted);
  if (performance.now() < until) requestAnimationFrame(frame);
  else window.__kaDeskWordsWatched = true;
};
window.__kaDeskWordsWatched = false;
requestAnimationFrame(frame);
"""


@when("the stones and their words are watched in every frame")
def watch_words(context: Context) -> None:
    run(page(context), _WATCH_JS, WATCH_SECONDS)
    context.words_watch_started = time.monotonic()


@then("in every frame watched, every stone the scene drew carried its words inside it, and no words were drawn without their stone")
def words_on_their_stone_in_every_frame(context: Context) -> None:
    on = page(context)
    left = WATCH_SECONDS + 3 - (time.monotonic() - context.words_watch_started)
    wait_until(lambda: bool(on.evaluate("() => window.__kaDeskWordsWatched")), max(1, int(left * 1000)),
               lambda: "The frames were not all watched.")
    frames = on.evaluate("() => window.__kaDeskWordFrames")
    assert frames, "No frame was watched."
    loose = on.evaluate(
        "() => { const s = document.querySelector('[data-scene]'); const found = [];"
        " const w = document.createTreeWalker(s, NodeFilter.SHOW_TEXT);"
        " for (let n = w.nextNode(); n; n = w.nextNode()) { if (!n.textContent.trim()) continue;"
        "   const o = n.parentElement && n.parentElement.closest('[data-scene-object]');"
        "   if (!o || (o.getAttribute('data-scene-object') !== 'stone' && o.getAttribute('data-scene-object') !== 'plate'))"
        "     found.push(n.textContent.trim()); } return found; }"
    )
    wrong = []
    for index, noted in enumerate(frames):
        for stone in noted:
            box, own = stone["box"], stone["own"]
            if not stone["words"] or box is None:
                wrong.append(f"frame {index}: the stone {stone['name']!r} carries no words")
                continue
            if (box["left"] < own["left"] - 1 or box["right"] > own["right"] + 1
                    or box["top"] < own["top"] - 1 or box["bottom"] > own["bottom"] + 1):
                wrong.append(f"frame {index}: the words {stone['words']!r} lie outside the stone {stone['name']!r}")
    assert not loose, f"The scene draws words that stand on no stone and no plate: {loose}"
    assert not wrong, f"A stone's words did not stay on it in every frame ({len(frames)} frames): {wrong[:6]}"


@then('the scene draws no words "{words}"')
def no_such_words(context: Context, words: str) -> None:
    on = page(context)
    wait_until(
        lambda: all(stone["words"] != words for stone in stones(on)),
        WAIT_MS,
        lambda: f"A stone still carries the words {words!r}: {[(s['name'], s['words']) for s in stones(on)]}.",
    )


# ---------------------------------------------------------------------------------------------
# Then — the scene's other words, and what the panels say


@then("every word of the scene lies on a gate's plate or on its own stone")
def words_on_plates_or_stones(context: Context) -> None:
    loose = run_js(
        page(context),
        """
        const scene = sceneEl();
        const found = [];
        const walker = document.createTreeWalker(scene, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          if (!node.textContent.trim()) continue;
          const holder = node.parentElement;
          const object = holder && holder.closest('[data-scene-object]');
          const kind = object ? object.getAttribute('data-scene-object') : null;
          if (kind !== 'plate' && kind !== 'stone') found.push(node.textContent.trim().slice(0, 60));
        }
        return found;
        """,
    )
    assert not loose, f"The scene shows words on neither a plate nor a stone: {loose}"


def _audit_words(runs: list[str]) -> set[str]:
    words = {"Audit"}
    for given in runs:
        if given.startswith(AUDIT_PREFIX) and plain_words(given[len(AUDIT_PREFIX):]).strip():
            words.add(plain_words(given[len(AUDIT_PREFIX):]) + " Audit")
        elif plain_words(given).strip():
            words.add(plain_words(given))
    return words


@then("every word the scene shows is a gate's name or a stone's plain words, and a part of the project view shows that gate's name or that stone's step and run")
def scene_words_match_parts(context: Context) -> None:
    on = page(context)
    found = stones_with_words(on)
    parts = run(
        on,
        "const names = argument; const texts = [];"
        " for (const h of document.querySelectorAll('h1, h2, h3, h4, h5, h6, [role=heading]')) {"
        "   if (!names.includes(h.textContent.trim())) continue;"
        "   const s = h.closest('section'); if (s) texts.push(s.innerText); }"
        " return texts.join('\\n');",
        list(HEADINGS),
    )
    lines = [line.strip() for line in str(parts).split("\n")]
    runs = [line[len(IDENTIFIED):].strip() for line in lines if line.startswith(IDENTIFIED)]
    plates = run_js(on, "return objectsOf('plate').map(p => (p.innerText || '').replace(/\\s+/g, ' ').trim());")
    wrong = [f"the plate {text!r} is shown by no part" for text in plates if text not in str(parts)]  # type: ignore[union-attr]
    for stone in found:
        name = stone["name"]
        if f"Step: {name}" not in lines:
            wrong.append(f"no part shows \"Step: {name}\" for the stone that carries {stone['words']!r}")
        allowed = _audit_words(runs) if name == AUDIT else {plain_words(name)}
        if stone["words"] not in allowed:
            wrong.append(f"the stone {name!r} carries {stone['words']!r}, which is not among {sorted(allowed)}")
    assert not wrong, f"The scene shows words the parts do not say: {wrong}"


# ---------------------------------------------------------------------------------------------
# Then — the gate and the posts keep their places


@then("the gate and the first {posts:d} posts stand on the water plane within 3% of its width and depth of the reference's places, after one shift shared by all")
def gate_and_posts_at_reference(context: Context, posts: int) -> None:
    on = page(context)
    the_objects(context, "post", posts)
    found = plane_places(on)
    assert not found["problems"], f"The objects do not stand on one water plane: {found['problems']}"
    places = found["places"]
    post_named = {entry["name"]: entry for entry in places["post"]}
    post_names = sorted(post_named, key=lambda n: int(n.rsplit(" ", 1)[-1]) if n.rsplit(" ", 1)[-1].isdigit() else 0)
    assert len(post_names) >= posts and places["gate"], (
        f"The plane holds {len(places['gate'])} gates and {len(post_names)} posts."
    )
    pairs = [(places["gate"][0], REFERENCE_GATE, f"gate {places['gate'][0]['name']!r}")]
    pairs += [(post_named[n], REFERENCE_POSTS[i], f"post {n!r}") for i, n in enumerate(post_names[:posts])]
    dx = [entry["x"] - ref[0] / REFERENCE_PLANE[0] for entry, ref, _ in pairs]
    dy = [entry["y"] - ref[1] / REFERENCE_PLANE[1] for entry, ref, _ in pairs]
    sx, sy = (max(dx) + min(dx)) / 2, (max(dy) + min(dy)) / 2
    wrong = [
        f"the {label} stands {abs(ex - sx):.3f} of the width and {abs(ey - sy):.3f} of the depth off"
        for (_entry, _ref, label), ex, ey in zip(pairs, dx, dy)
        if abs(ex - sx) > PLACE_TOLERANCE or abs(ey - sy) > PLACE_TOLERANCE
    ]
    assert not wrong, f"The gate and the posts do not stand at the reference's places, after the shift ({sx:.3f}, {sy:.3f}): {wrong}"
