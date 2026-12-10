"""The steps of the scenarios in which the "Pause motion" control and macOS's reduced-motion setting
each stop all motion, at once and at its resting geometry, keep every word, and start the scene
again with no entrance; and in which the pause is not kept between launches.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
macOS's reduced-motion setting is the test build's fake of it, which `features/ka_desk.py` names.
The words a step looks for are "Pause motion", "Motion paused" and "Motion reduced by macOS",
which the change's spec pins (UXD UX-I16).
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from motion_context import (
    SCREEN_TIMEOUT_MS,
    AT_ONCE_MS,
    TAB_LIMIT,
    desk,
    page,
    the_pause_control,
    part_places,
    the_geometry,
    unturned,
    settings_fields,
    nothing_runs,
)
from motion_frames import part_off_rest
from motion_page import (
    MOTION_PAUSED,
    MOTION_REDUCED,
    PAUSE_MOTION,
    STILL_PX,
    differs_from_rest,
    moved_objects,
    pause_control,
    pause_state,
    scene_facings,
    wait_until,
    watch_scene,
    words_on_screen,
)
from playwright.sync_api import Page


@when("macOS starts asking for reduced motion")
def macos_asks_for_reduced_motion(context: Context) -> None:
    context.changed_at = time.monotonic()
    desk(context).set_reduced_motion(True)


@when("macOS stops asking for reduced motion")
def macos_stops_asking(context: Context) -> None:
    context.changed_at = time.monotonic()
    desk(context).set_reduced_motion(False)


@when("the words on the screen are noted")
def note_words(context: Context) -> None:
    context.noted_words = words_on_screen(page(context))


@when('the owner presses the "Pause motion" control')
def press_pause(context: Context) -> None:
    on = page(context)
    the_pause_control(on)
    pause_control(on).first.click()
    context.pressed_at = time.monotonic()


@when('the owner reaches the "Pause motion" control with Tab alone and presses {key}')
def tab_to_pause_and_press(context: Context, key: str) -> None:
    on = page(context)
    tab_to_pause(on)
    on.keyboard.press(key)


@when('the owner reaches the "Pause motion" control with Tab alone')
def tab_to_pause_only(context: Context) -> None:
    tab_to_pause(page(context))


def tab_to_pause(on: Page) -> None:
    the_pause_control(on)
    control = pause_control(on).first
    for _ in range(TAB_LIMIT):
        on.keyboard.press("Tab")
        if control.evaluate("element => element === document.activeElement"):
            return
    raise AssertionError(f'Tab never brought focus to "{PAUSE_MOTION}" in {TAB_LIMIT} presses.')


@when("the page is marked, so that a reload would show")
def mark_page(context: Context) -> None:
    page(context).evaluate("() => { window.__kaDeskScenarioMark = 'not reloaded'; }")


@when("the settings file's fields are noted")
def note_settings_fields(context: Context) -> None:
    context.noted_settings_fields = settings_fields(desk(context))


@then('the "Pause motion" control reads as pressed, with "Motion paused" beside it')
def reads_pressed(context: Context) -> None:
    check_pressed(page(context), True, SCREEN_TIMEOUT_MS // 30)


@then('at once, the "Pause motion" control reads as pressed, with "Motion paused" beside it')
def reads_pressed_at_once(context: Context) -> None:
    check_pressed(page(context), True, AT_ONCE_MS)


@then('the "Pause motion" control reads as not pressed, with no "Motion paused" beside it')
def reads_not_pressed(context: Context) -> None:
    check_pressed(page(context), False, SCREEN_TIMEOUT_MS // 30)


def check_pressed(on: Page, pressed: bool, timeout_ms: int) -> None:
    the_pause_control(on)

    def holds() -> bool:
        state = pause_state(on)
        return (
            state["found"] == 1
            and state["pressed"] == ("true" if pressed else "false")
            and (MOTION_PAUSED in state["words"]) == pressed
        )

    wait_until(
        holds,
        timeout_ms,
        lambda: (
            f'The control should read as {"pressed" if pressed else "not pressed"}: its aria-pressed '
            f'is {pause_state(on).get("pressed")!r} and the header reads {pause_state(on)["words"]!r}.'
        ),
    )


@then('the header says "Motion reduced by macOS" beside the "Pause motion" control')
def header_says_reduced(context: Context) -> None:
    on = page(context)
    the_pause_control(on)
    wait_until(
        lambda: MOTION_REDUCED in pause_state(on)["words"],
        2_000,
        lambda: f"The header reads {pause_state(on)['words']!r}.",
    )


@then('the header no longer says "Motion reduced by macOS"')
def header_no_longer_reduced(context: Context) -> None:
    on = page(context)
    wait_until(
        lambda: MOTION_REDUCED not in pause_state(on)["words"],
        3_000,
        lambda: f"The header reads {pause_state(on)['words']!r}.",
    )


@then("within {seconds:g} seconds, with no input, nothing on the screen moves")
def stops_within(context: Context, seconds: float) -> None:
    on = page(context)
    left = max(1, int(seconds * 1000 - (time.monotonic() - context.changed_at) * 1000))
    wait_until(
        lambda: not nothing_runs(on),
        left,
        lambda: f"Motion goes on: {nothing_runs(on)[:10]}",
    )
    looks = watch_scene(on, 1.0)
    moved = {name for look in looks[1:] for name in moved_objects(looks[0], look)}
    assert not moved, f"These scene objects still move: {sorted(moved)}"


@then("for {seconds:g} seconds, nothing in the scene moves")
def scene_still_for(context: Context, seconds: float) -> None:
    on = page(context)
    looks = watch_scene(on, seconds)
    moved = {name for look in looks[1:] for name in moved_objects(looks[0], look)}
    assert not moved, f"These scene objects moved: {sorted(moved)}"
    running = [look["running"] for look in looks if look["running"]]
    assert not running, f"Animations were running: {running[:5]}"


@then("within {seconds:g} seconds, with no input, the scene moves again")
def scene_moves_again(context: Context, seconds: float) -> None:
    on = page(context)
    first = the_geometry(on)
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        time.sleep(0.1)
        if moved_objects(first, the_geometry(on)):
            return
    raise AssertionError(f"Nothing in the scene moved within {seconds} seconds.")


@then("at once, the scene stands at its noted resting geometry, in its unturned pose")
def scene_at_rest_at_once(context: Context) -> None:
    check_scene_at_rest(context, AT_ONCE_MS)


@then("the scene stands at its noted resting geometry, in its unturned pose")
def scene_at_rest(context: Context) -> None:
    check_scene_at_rest(context, AT_ONCE_MS)


def check_scene_at_rest(context: Context, timeout_ms: int) -> None:
    on = page(context)

    def wrong() -> list[str]:
        return differs_from_rest(context.noted_geometry, the_geometry(on)) + unturned(
            context.noted_facings, scene_facings(on)
        )

    wait_until(lambda: not wrong(), timeout_ms, lambda: f"The scene is not at rest: {wrong()[:10]}")


@then("at once, every part stands at its noted resting place, fully opaque")
def parts_at_rest_at_once(context: Context) -> None:
    on = page(context)

    def wrong() -> list[str]:
        now = part_places(on)
        found = []
        for name, rest in context.noted_part_places.items():
            place = now.get(name)
            if place is None:
                found.append(f"{name} is not drawn")
            elif part_off_rest(place, rest) >= STILL_PX or place["opacity"] < 0.99:
                found.append(f"{name} stands {part_off_rest(place, rest):.1f} CSS pixels off, opacity {place['opacity']:.2f}")
        return found

    wait_until(lambda: not wrong(), AT_ONCE_MS, lambda: f"Parts are not at rest: {wrong()}")


@then('the screen shows the same words as when they were noted, with "Motion paused" added')
def same_words(context: Context) -> None:
    now = words_on_screen(page(context))
    assert MOTION_PAUSED in now, f'"{MOTION_PAUSED}" is not on the screen.'
    without = " ".join(now.replace(MOTION_PAUSED, " ").split())
    before = " ".join(context.noted_words.replace(MOTION_PAUSED, " ").split())
    assert without == before, f"The words on the screen changed from {before!r} to {without!r}."


@then("the settings file holds the fields it held when they were noted, and no word of motion or pause")
def settings_unchanged_by_pause(context: Context) -> None:
    mac = desk(context)
    assert settings_fields(mac) == context.noted_settings_fields, (
        f"The settings file's fields changed from {context.noted_settings_fields} to {settings_fields(mac)}."
    )
    text = mac.the_settings_file().read_text(encoding="utf-8").lower()
    for word in ("motion", "pause"):
        assert word not in text, f"The settings file holds the word {word!r}."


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
