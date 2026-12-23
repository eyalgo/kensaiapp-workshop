"""What the steps of the approved scene share: the measures they hold the page to, taken from the
reference and from DESIGN.md, and the reads more than one of them makes, such as the plates, the
sun's disc and what lies in front of it. It defines no step.

What a read measures on the page, and the contract it relies on, are `features/approved_scene.py`'s
and `features/approved_scene_page.py`'s.
"""

from __future__ import annotations

import math

from approved_scene import luminance, wait_until
from approved_scene_page import objects_of, run_js, scene_objects
from behave.runner import Context
from journey_server_fixture import ScriptedServer
from motion_context import NEW_THING_TIMEOUT_MS, page


AMBIENT = ("sun", "rays", "ring")
# What the reference draws (DESIGN.md § Motion): the sun's swell, and one turn of the rays and of
# the ring, in seconds.
SWELL_TOP = 1.035
RAYS_TURN_SECONDS = 140.0
RING_TURN_SECONDS = 90.0
# How far a measured rate may stand from the design's, as a fraction of it.
RATE_TOLERANCE = 0.15
# The post and its cap in the reference, in CSS pixels before the perspective is drawn
# (project-view-running.html lines 40-41): the post 7 by 74, the cap 19 by 22 inside a 3px outline.
REFERENCE_POST_WIDTH = 7.0
REFERENCE_POST_HEIGHT = 74.0
REFERENCE_CAP_SIDE = (25.0 + 28.0) / 2
SIZE_TOLERANCE = 0.10
PLACE_TOLERANCE = 0.03
OBJECT_KINDS = ("stone", "gate", "post")
# The water lines (DESIGN.md § Motion, Water lines; § Elevation & Depth).
LINE_WIDTH = 2.0
LINE_SPACING = 46.0
LINE_TRAVEL_SECONDS = 9.0
LONG_NAME_WORDS = "Lantern bridge over the long harbour where the stones lie and the gate stands"


def server(context: Context) -> ScriptedServer:
    scripted = getattr(context, "scripted_server", None)
    assert scripted is not None, "No instance's core holds a scripted journey server."
    return scripted


def the_objects(context: Context, kind: str, at_least: int = 1) -> list[dict]:
    on = page(context)
    wait_until(
        lambda: len(objects_of(scene_objects(on), kind)) >= at_least,
        NEW_THING_TIMEOUT_MS,
        lambda: f"The scene draws {len(objects_of(scene_objects(on), kind))} objects of the kind "
        f"{kind!r}, not at least {at_least}: {[(o['kind'], o['name']) for o in scene_objects(on)]}.",
    )
    return objects_of(scene_objects(on), kind)


def centre(box: dict) -> tuple[float, float]:
    return (box["left"] + box["right"]) / 2, (box["top"] + box["bottom"]) / 2


def overlaps(a: dict, b: dict, by: float = 0.5) -> bool:
    return (
        min(a["right"], b["right"]) - max(a["left"], b["left"]) > by
        and min(a["bottom"], b["bottom"]) - max(a["top"], b["top"]) > by
    )


def sun_disc(context: Context) -> tuple[float, float, float]:
    """The sun's centre and radius: a disc, or its upper half, drawn by the sun object."""
    box = the_objects(context, "sun")[0]["box"]
    radius = box["width"] / 2
    return (box["left"] + box["right"]) / 2, box["top"] + radius, radius


def sun_in_front(stack: list[dict]) -> bool:
    """Whether the sun is drawn at a point with nothing of the sky, the water, the rays or the ring
    in front of it. A stone, gate, post, mark or plate may stand in front of it."""
    for entry in stack:
        if entry["kind"] == "sun":
            return True
        if entry["kind"] in ("rays", "ring", "water", "sky", "horizon", "none"):
            return False
    return False


def water_covers_sun(stack: list[dict]) -> bool:
    """Whether, at a point, the sun is not drawn or the water is drawn in front of it."""
    kinds = [entry["kind"] for entry in stack]
    if "sun" not in kinds:
        return bool(kinds)
    return "water" in kinds[: kinds.index("sun")]


def march(shot, start: tuple[float, float], direction: tuple[float, float], reach: float):
    """The pixels from `start` outward along `direction`, one CSS pixel apart."""
    dx, dy = direction
    length = math.hypot(dx, dy)
    dx, dy = dx / length, dy / length
    found = []
    for step in range(int(reach)):
        pixel = shot.at(start[0] + dx * step, start[1] + dy * step)
        if pixel is None:
            break
        found.append(pixel)
    return found


def outlined(pixels: list, inside, dark: float = 0.03, within: int = 5) -> bool:
    """Whether, once the run leaves the colours `inside` accepts, a dark pixel comes within
    `within` pixels: an outline between the fill and whatever lies beyond it."""
    for index, pixel in enumerate(pixels):
        if inside(pixel):
            continue
        return any(luminance(p) < dark for p in pixels[index:index + within])
    return False


def part_and_header_boxes(context: Context) -> list[tuple[str, dict]]:
    found = run_js(
        page(context),
        """
        const boxes = partSections().map(s => [s.querySelector('h1, h2, h3, h4, h5, h6, [role=heading]').textContent.trim(),
                                                rect(s.getBoundingClientRect())]);
        const header = headerEl();
        if (header) boxes.push(['the header', rect(header.getBoundingClientRect())]);
        return boxes;
        """,
    )
    return [(name, box) for name, box in found]  # type: ignore[misc]


def plates(context: Context) -> list[dict]:
    return run_js(  # type: ignore[return-value]
        page(context),
        """
        return objectsOf('plate').map(el => {
          const range = document.createRange();
          range.selectNodeContents(el);
          const lines = [...range.getClientRects()].filter(r => r.width > 0 && r.height > 0);
          const own = el.getBoundingClientRect();
          const clipped = [el, ...el.querySelectorAll('*')].some(node => {
            const s = getComputedStyle(node);
            const hides = s.overflowX !== 'visible' || s.overflowY !== 'visible';
            return s.textOverflow === 'ellipsis'
              || (hides && (node.scrollWidth > node.clientWidth + 1 || node.scrollHeight > node.clientHeight + 1));
          });
          const holder = [el, ...el.querySelectorAll('*')].find(node =>
            [...node.childNodes].some(child => child.nodeType === 3 && child.textContent.trim())) || el;
          return {
            name: el.getAttribute('data-scene-for'),
            text: (el.innerText || el.textContent || '').replace(/\\s+/g, ' ').trim(),
            box: rect(own),
            lineTops: [...new Set(lines.map(r => Math.round(r.top)))],
            outside: lines.filter(r => r.left < own.left - 1 || r.right > own.right + 1
                                    || r.top < own.top - 1 || r.bottom > own.bottom + 1).length,
            clipped,
            fontSize: getComputedStyle(holder).fontSize,
          };
        });
        """,
    )


def plate_of(context: Context, gate: str) -> dict:
    on = page(context)
    wait_until(
        lambda: any(item["name"] == gate for item in plates(context)),
        NEW_THING_TIMEOUT_MS,
        lambda: f"No plate is drawn for the gate {gate!r}: the scene draws "
        f"{[(o['kind'], o['name']) for o in scene_objects(on)]}.",
    )
    return [item for item in plates(context) if item["name"] == gate][0]


def clear_of_parts(context: Context, where: str) -> list[str]:
    boxes = part_and_header_boxes(context)
    return [
        f"{where}: the plate of {plate['name'][:40]!r} at {plate['box']} overlaps {name}"
        for plate in plates(context)
        for name, box in boxes
        if overlaps(plate["box"], box)
    ]
