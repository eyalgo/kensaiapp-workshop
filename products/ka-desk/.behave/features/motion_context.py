"""What the motion steps share: the scenario's Mac and page, the timeouts, and the measures several
step files take of the page. It defines no step. What each measure reads, and the contract the design
makes testable to read it, is `features/motion_page.py`'s and `features/motion_frames.py`'s.
"""

from __future__ import annotations

import json
from collections.abc import Iterable

from behave.runner import Context
from ka_desk import Desk, new_desk
from motion_frames import at_rest, frames_with_every_part, wait_for_recording
from motion_page import (
    PART_HEADINGS,
    PAUSE_MOTION,
    STILL_PX,
    objects_of,
    pause_state,
    run_js,
    scene_geometry,
    turn_from,
    wait_until,
)
from playwright.sync_api import Page


SCREEN_TIMEOUT_MS = 60_000


# How long a step waits for something this change adds before it says it is not there.
NEW_THING_TIMEOUT_MS = 10_000


# How long ka-desk is given to follow a change of macOS's setting, or a press, "at once".
AT_ONCE_MS = 250


# Longer than the entrance and its stagger together (DESIGN.md § Components, Motion).
SETTLE_SECONDS = 2.0


ENTRANCE_RECORD_SECONDS = 8.0


WATCH_RECORD_SECONDS = 4.0


TAB_LIMIT = 60


def desk(context: Context) -> Desk:
    if not hasattr(context, "desk"):
        context.desk = new_desk()
        context.add_cleanup(context.desk.clean_up)
    return context.desk


def page(context: Context) -> Page:
    current = desk(context).page
    assert current is not None, "ka-desk is not open."
    return current


def window_size(on: Page) -> dict:
    return on.evaluate("() => ({width: window.innerWidth, height: window.innerHeight})")


def the_pause_control(on: Page) -> dict:
    """The pause control, once the header holds exactly one; fails when it does not."""
    wait_until(
        lambda: pause_state(on)["found"] == 1,
        NEW_THING_TIMEOUT_MS,
        lambda: (
            f'The header holds {pause_state(on)["found"]} controls named "{PAUSE_MOTION}"; '
            f'it reads {pause_state(on)["words"]!r}.'
        ),
    )
    return pause_state(on)


def part_boxes(on: Page) -> dict[str, dict]:
    return run_js(  # type: ignore[return-value]
        on,
        """
        const found = {};
        for (const name of HEADINGS) {
          const section = partNamed(name);
          if (!section) continue;
          const r = section.getBoundingClientRect();
          found[name] = {left: r.left, top: r.top, right: r.right, bottom: r.bottom};
        }
        return found;
        """,
    )


def part_places(on: Page) -> dict[str, dict]:
    return run_js(  # type: ignore[return-value]
        on,
        """
        const found = {};
        for (const name of HEADINGS) {
          const section = partNamed(name);
          if (section) found[name] = partPlace(section);
        }
        return found;
        """,
    )


def header_control_boxes(on: Page) -> list[dict]:
    return on.evaluate(
        """() => {
            const header = document.querySelector('header, [role=banner]');
            if (!header) return [];
            return [...header.querySelectorAll('button, a[href], input, [role=button], [role=link]')]
              .map(el => { const r = el.getBoundingClientRect();
                           return {left: r.left, top: r.top, right: r.right, bottom: r.bottom}; });
        }"""
    )


def boxes_differ(before: dict, after: dict) -> bool:
    return any(abs(before[edge] - after[edge]) > STILL_PX for edge in ("left", "top", "right", "bottom"))


def the_geometry(on: Page) -> dict:
    found = scene_geometry(on)
    assert found is not None, "No scene is drawn."
    return found


def horizon_line(geometry: dict) -> float:
    horizons = objects_of(geometry, "horizon")
    assert horizons, "The scene draws no horizon."
    box = horizons[0]["box"]
    return (box["top"] + box["bottom"]) / 2


def clouds_above_horizon(geometry: dict) -> list[str]:
    line = horizon_line(geometry)
    return [
        f"a cloud's bottom edge is at {cloud['box']['bottom']:.1f}, below the horizon at {line:.1f}"
        for cloud in objects_of(geometry, "cloud")
        if cloud["box"]["bottom"] > line + STILL_PX
    ]


def unturned(rest: dict, now: dict, within: float = 0.5) -> list[str]:
    turns = turn_from(rest, now)
    assert turns, "Neither the sky nor the horizon is drawn, so the scene's turn cannot be read."
    return [
        f"the {kind} is turned {about_y:.2f} degrees about the vertical axis and {about_x:.2f} about the horizontal one"
        for kind, (about_y, about_x) in turns.items()
        if abs(about_y) > within or abs(about_x) > within
    ]


def recorded(context: Context) -> dict:
    found = wait_for_recording(page(context), context.recording_seconds)
    frames = frames_with_every_part(found["frames"])
    assert frames, f"No frame was drawn with all five parts: {len(found['frames'])} frames were noted."
    return {**found, "frames": frames, "rest": frames[-1]["parts"]}


def not_at_rest(frame: dict, rest: dict) -> list[str]:
    return [name for name in PART_HEADINGS if not at_rest(frame["parts"][name], rest[name])]


def settings_fields(mac: Desk) -> list[str]:
    def walk(value: object, prefix: str) -> Iterable[str]:
        if isinstance(value, dict):
            for key, inner in value.items():
                yield f"{prefix}{key}"
                yield from walk(inner, f"{prefix}{key}.")
        elif isinstance(value, list):
            for inner in value:
                yield from walk(inner, f"{prefix}[].")

    data = json.loads(mac.the_settings_file().read_text(encoding="utf-8"))
    return sorted(set(walk(data, "")))


def nothing_runs(on: Page) -> list[str]:
    return on.evaluate(
        """() => {
            const found = [];
            for (const el of document.querySelectorAll('*')) {
              for (const pseudo of [null, '::before', '::after']) {
                const style = getComputedStyle(el, pseudo);
                const animated = style.animationName.split(',').some(name => name.trim() !== 'none');
                const durations = style.transitionDuration.split(',').map(d => parseFloat(d) || 0);
                const transitioned = style.transitionProperty !== 'none' && durations.some(d => d > 0);
                if (animated || transitioned) found.push(`${el.tagName}${pseudo || ''}`);
              }
            }
            const running = document.getAnimations().filter(a => a.playState === 'running').length;
            if (running) found.push(`${running} running animations`);
            return found;
        }"""
    )
