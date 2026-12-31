"""What the scenarios of the approved scene read from ka-desk's page as the browser draws it: the
scene's objects and their boxes, the horizon, what stands in front of what at a point, a screenshot
of the scene's own drawing, places on the water plane drawn untilted, and each object's turn and
scale. It defines no step.

The contract these reads rely on, and the one-look changes each makes and puts back, are
`features/approved_scene.py`'s.
"""

from __future__ import annotations

from approved_scene import Shot, TILT_DEGREES, TILT_TOLERANCE
from playwright.sync_api import Page


# ---------------------------------------------------------------------------------------------
# The page


_COMMON_JS = r"""
const drawn = (el) => {
  const r = el.getBoundingClientRect();
  if (r.width <= 0 || r.height <= 0) return false;
  return el.checkVisibility({opacityProperty: true, visibilityProperty: true});
};
const rect = (r) => ({left: r.left, top: r.top, right: r.right, bottom: r.bottom,
                      width: r.width, height: r.height});
const sceneEl = () => document.querySelector('[data-scene]');
const objectsOf = (kind) => {
  const scene = sceneEl();
  if (!scene) return [];
  return [...scene.querySelectorAll(`[data-scene-object="${kind}"]`)].filter(drawn);
};
const unionBox = (el, skip) => {
  let l = Infinity, t = Infinity, r = -Infinity, b = -Infinity;
  for (const node of [el, ...el.querySelectorAll('*')]) {
    if (skip && node !== el && skip(node)) continue;
    const q = node.getBoundingClientRect();
    if (q.width <= 0 && q.height <= 0) continue;
    l = Math.min(l, q.left); t = Math.min(t, q.top); r = Math.max(r, q.right); b = Math.max(b, q.bottom);
  }
  if (l === Infinity) return null;
  return {left: l, top: t, right: r, bottom: b, width: r - l, height: b - t};
};
const isMark = (node) => node.closest('[data-scene-object="mark"], [data-scene-object="plate"]') !== null;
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
const TILT = %TILT%, TOL = %TOL%;
const tiltOf = (el) => {
  const m = ownMatrix(el);
  // The upper 3 by 3 of a rotation about the horizontal axis: m22 = cos, m23 = sin.
  return Math.atan2(m.m23, m.m22) * 180 / Math.PI;
};
const isTilted = (el) => Math.abs(tiltOf(el) - TILT) <= TOL;
const tiltedAncestor = (el) => {
  for (let node = el.parentElement; node; node = node.parentElement) {
    if (node.hasAttribute && node.hasAttribute('data-scene')) {
      return isTilted(node) ? node : null;
    }
    if (isTilted(node)) return node;
  }
  return null;
};
const tiltedInScene = () => {
  const scene = sceneEl();
  if (!scene) return [];
  return [scene, ...scene.querySelectorAll('*')].filter(isTilted);
};
const facing = (el) => {
  let m = ownMatrix(el);
  for (let node = el.parentElement; node; node = node.parentElement) m = ownMatrix(node).multiply(m);
  const n = m.transformPoint(new DOMPoint(0, 0, 1, 0));
  const length = Math.hypot(n.x, n.y, n.z) || 1;
  return {x: n.x / length, y: n.y / length, z: n.z / length};
};
const chainOpacity = (el) => {
  let o = 1;
  for (let node = el; node; node = node.parentElement) o *= parseFloat(getComputedStyle(node).opacity);
  return o;
};
const HEADINGS = ["What waits on you", "Running now", "Where the project stands",
                  "Seeds not yet picked", "Walked so far"];
const partSections = () => {
  const found = [];
  for (const heading of document.querySelectorAll('h1, h2, h3, h4, h5, h6, [role=heading]')) {
    if (!HEADINGS.includes(heading.textContent.trim())) continue;
    const section = heading.closest('section');
    if (section && !found.includes(section)) found.push(section);
  }
  return found;
};
const headerEl = () => document.querySelector('header, [role=banner]');
const horizonY = () => {
  const h = objectsOf('horizon')[0];
  if (!h) return null;
  const r = h.getBoundingClientRect();
  return (r.top + r.bottom) / 2;
};
// Elements made hit-testable for one look, and put back.
const hitStack = (points) => {
  const scene = sceneEl();
  const inert = [];
  for (let n = scene; n; n = n.parentElement) {
    if (n.hasAttribute && n.hasAttribute('inert')) { inert.push(n); n.removeAttribute('inert'); }
  }
  const touched = [];
  for (const el of [scene, ...scene.querySelectorAll('*')]) {
    touched.push([el, el.style.getPropertyValue('pointer-events'), el.style.getPropertyPriority('pointer-events')]);
    el.style.setProperty('pointer-events', 'auto', 'important');
  }
  const found = points.map(([x, y]) => {
    const kinds = [];
    for (const el of document.elementsFromPoint(x, y)) {
      if (!scene.contains(el)) continue;
      const object = el.closest('[data-scene-object]');
      const kind = object && scene.contains(object) ? object.getAttribute('data-scene-object') : 'none';
      const name = object ? object.getAttribute('data-scene-for') : null;
      if (kinds.length === 0 || kinds[kinds.length - 1].kind !== kind || kinds[kinds.length - 1].name !== name) {
        kinds.push({kind, name});
      }
    }
    return kinds;
  });
  for (const [el, value, priority] of touched) {
    if (value) el.style.setProperty('pointer-events', value, priority); else el.style.removeProperty('pointer-events');
  }
  for (const n of inert) n.setAttribute('inert', '');
  return found;
};
""".replace("%TILT%", repr(TILT_DEGREES)).replace("%TOL%", repr(TILT_TOLERANCE))


def run_js(on: Page, body: str, argument: object = None) -> object:
    return on.evaluate("(argument) => {" + _COMMON_JS + body + "}", argument)


def scene_objects(on: Page) -> list[dict]:
    """Each drawn object of the scene: its kind, its mark, its name, its own box and the box of
    everything inside it, in window coordinates."""
    return run_js(  # type: ignore[return-value]
        on,
        """
        const scene = sceneEl();
        if (!scene) return [];
        return [...scene.querySelectorAll('[data-scene-object]')].filter(drawn).map(el => ({
          kind: el.getAttribute('data-scene-object'),
          mark: el.getAttribute('data-scene-mark'),
          name: el.getAttribute('data-scene-for'),
          own: rect(el.getBoundingClientRect()),
          box: unionBox(el),
          bare: unionBox(el, isMark),
        }));
        """,
    )


def objects_of(found: list[dict], kind: str, mark: str | None = None) -> list[dict]:
    return [item for item in found if item["kind"] == kind and (mark is None or item["mark"] == mark)]


def horizon_y(on: Page) -> float:
    found = run_js(on, "return horizonY();")
    assert found is not None, "The scene draws no horizon."
    return float(found)  # type: ignore[arg-type]


def scene_box(on: Page) -> dict:
    found = run_js(on, "const s = sceneEl(); return s ? rect(s.getBoundingClientRect()) : null;")
    assert found is not None, "No scene is drawn."
    return found  # type: ignore[return-value]


def window_size(on: Page) -> dict:
    return on.evaluate("() => ({width: window.innerWidth, height: window.innerHeight})")


def hit_stacks(on: Page, points: list[tuple[float, float]]) -> list[list[dict]]:
    """For each point, the scene's objects drawn there, from front to back."""
    return run_js(on, "return hitStack(argument);", [list(p) for p in points])  # type: ignore[return-value]


def front_kind(stack: list[dict]) -> str | None:
    return stack[0]["kind"] if stack else None


_HIDE_JS = r"""
const scene = sceneEl();
const keep = new Set();
for (let n = scene; n; n = n.parentElement) keep.add(n);
const hidden = [];
const seen = new Set();
const hide = (el) => {
  if (seen.has(el)) return;
  seen.add(el);
  hidden.push([el, el.style.getPropertyValue('visibility'), el.style.getPropertyPriority('visibility')]);
  el.style.setProperty('visibility', 'hidden', 'important');
};
for (const ancestor of keep) {
  if (!ancestor.parentElement) continue;
  for (const sibling of ancestor.parentElement.children) if (!keep.has(sibling)) hide(sibling);
}
for (const kind of (argument || [])) {
  for (const el of scene.querySelectorAll(`[data-scene-object="${kind}"]`)) hide(el);
}
// A stone's words, the text inside its own element outside every object nested in it, are made
// invisible with the marks, as its ball is, so that a look at a stone's own colour reads the stone.
if ((argument || []).includes('mark')) {
  for (const stone of scene.querySelectorAll('[data-scene-object="stone"]')) {
    const walker = document.createTreeWalker(stone, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const holder = node.parentElement;
      if (node.textContent.trim() && holder && holder.closest('[data-scene-object]') === stone) hide(holder);
    }
  }
}
window.__kaDeskHidden = hidden;
"""

_SHOW_JS = r"""
for (const [el, value, priority] of (window.__kaDeskHidden || [])) {
  if (value) el.style.setProperty('visibility', value, priority); else el.style.removeProperty('visibility');
}
window.__kaDeskHidden = [];
"""


def scene_shot(on: Page, hide_kinds: tuple[str, ...] = (), clip: dict | None = None) -> Shot:
    """The scene's pixels, with everything but the scene, and the scene's objects of
    `hide_kinds`, made invisible for this one look. When `hide_kinds` holds `mark`, each stone's
    words are made invisible with the marks."""
    run_js(on, _HIDE_JS, list(hide_kinds))
    try:
        on.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")
        if clip is None:
            size = window_size(on)
            clip = {"x": 0, "y": 0, "width": size["width"], "height": size["height"]}
        png = on.screenshot(clip=clip, animations="allow")
    finally:
        run_js(on, _SHOW_JS)
    return Shot(png, clip["x"], clip["y"])


_FLATTEN_JS = r"""
const flattened = [];
const flat = (el) => {
  for (const prop of ['transform', 'rotate']) {
    flattened.push([el, prop, el.style.getPropertyValue(prop), el.style.getPropertyPriority(prop)]);
    el.style.setProperty(prop, 'none', 'important');
  }
};
for (const el of tiltedInScene()) flat(el);
window.__kaDeskFlattened = flattened;
return flattened.length / 2;
"""

_UNFLATTEN_JS = r"""
for (const [el, prop, value, priority] of (window.__kaDeskFlattened || [])) {
  if (value) el.style.setProperty(prop, value, priority); else el.style.removeProperty(prop);
}
window.__kaDeskFlattened = [];
"""


def flatten(on: Page) -> int:
    """Draw every element of the scene tilted 64 degrees untilted, until `unflatten`."""
    return int(run_js(on, _FLATTEN_JS))  # type: ignore[arg-type]


def unflatten(on: Page) -> None:
    run_js(on, _UNFLATTEN_JS)


def plane_places(on: Page) -> dict:
    """Where each stone, gate and post stands on the water plane, drawn untilted for this one
    look: a stone's place is its centre, a gate's or a post's its foot, each as a fraction of the
    plane's width and depth. `problems` names each object that lies on no plane tilted 64 degrees."""
    found = run_js(
        on,
        """
        const problems = [];
        const planes = new Set();
        const kinds = ['stone', 'gate', 'post'];
        for (const kind of kinds) {
          for (const el of objectsOf(kind)) {
            const plane = tiltedAncestor(el);
            if (!plane) problems.push(`the ${kind} "${el.getAttribute('data-scene-for')}" lies on no plane tilted ${TILT} degrees`);
            else planes.add(plane);
          }
        }
        if (problems.length || planes.size !== 1) {
          if (!problems.length) problems.push(`the stones, gates and posts lie on ${planes.size} planes, not one`);
          return {problems, places: {}};
        }
        const plane = [...planes][0];
        const saved = [];
        const flat = (el) => {
          for (const prop of ['transform', 'rotate']) {
            saved.push([el, prop, el.style.getPropertyValue(prop), el.style.getPropertyPriority(prop)]);
            el.style.setProperty(prop, 'none', 'important');
          }
        };
        for (let n = plane; n && n !== document.documentElement; n = n.parentElement) flat(n);
        const p = plane.getBoundingClientRect();
        const places = {};
        for (const kind of kinds) {
          places[kind] = objectsOf(kind).map(el => {
            const own = el.getBoundingClientRect();
            const box = kind === 'stone' ? (own.width > 0 ? own : unionBox(el, isMark)) : unionBox(el, isMark);
            const x = (box.left + box.right) / 2;
            const y = kind === 'stone' ? (box.top + box.bottom) / 2 : box.bottom;
            return {name: el.getAttribute('data-scene-for'), x: (x - p.left) / p.width, y: (y - p.top) / p.height};
          });
        }
        for (const [el, prop, value, priority] of saved) {
          if (value) el.style.setProperty(prop, value, priority); else el.style.removeProperty(prop);
        }
        return {problems, places, plane: {width: p.width, height: p.height}};
        """,
    )
    return found  # type: ignore[return-value]


def transforms_of(on: Page, kinds: tuple[str, ...]) -> dict[str, list[dict]]:
    """For each object of `kinds`, the 2D turn in degrees and the scale of its element and of each
    element inside it, with the colours and opacity each draws."""
    return run_js(  # type: ignore[return-value]
        on,
        """
        const found = {};
        for (const kind of argument) {
          const el = objectsOf(kind)[0];
          if (!el) continue;
          found[kind] = [el, ...el.querySelectorAll('*')].map(node => {
            const m = ownMatrix(node);
            const style = getComputedStyle(node);
            return {
              turn: Math.atan2(m.m12, m.m11) * 180 / Math.PI,
              scale: Math.hypot(m.m11, m.m12),
              look: [style.backgroundColor, style.backgroundImage, style.borderTopColor,
                     style.color, style.fill, style.stroke, style.opacity].join('|'),
            };
          });
        }
        return found;
        """,
        list(kinds),
    )
