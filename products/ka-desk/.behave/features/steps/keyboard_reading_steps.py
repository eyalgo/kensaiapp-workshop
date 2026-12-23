"""Observe keyboard reading through the test build's browser page only.

The first-frame observer is installed before opening, so waiting for a visible
project cannot hide an initial focus or opacity failure. No product code is called.
"""

from __future__ import annotations

from behave import then, when
from behave.runner import Context
from ka_desk_steps import page
from playwright.sync_api import Locator, Page, TimeoutError as BrowserTimeout, expect

LEADING = "Nothing waits on you that ka-desk can show."


def leading_target(on: Page) -> Locator:
    # Text can be wrapped in an inline element; focus belongs to the reading line.
    target = on.get_by_text(LEADING, exact=True).locator(
        "xpath=ancestor-or-self::*[@tabindex][1]"
    )
    expect(target).to_have_text(LEADING)
    return target


@when("the owner prepares a keyboard opening with {mode}")
def prepare_opening(context: Context, mode: str) -> None:
    context.keyboard_mode = mode
    if mode == "reduced motion":
        context.execute_steps("When ka-desk is opened with reduced motion")
    elif mode == "narrow reflow":
        context.execute_steps("When ka-desk is opened in a window 320 CSS pixels wide")
    else:
        context.execute_steps("When ka-desk is opened in a window 1440 by 900 CSS pixels")
    if mode == "pause on":
        context.execute_steps('When the owner presses the "Pause motion" control')
    if mode == "double text":
        context.execute_steps("When the owner sets the text size to 200%")


@when("the first painted project reading is watched")
def watch_first_reading(context: Context) -> None:
    page(context).evaluate(
        """text => {
          window.__keyboardOpening = null;
          const sample = () => {
            const nodes = [...document.querySelectorAll('p, li, span, div')];
            const line = nodes.find(e => e.textContent.trim() === text &&
              ![...e.children].some(c => c.textContent.trim() === text));
            if (!line || !line.getClientRects().length) {
              requestAnimationFrame(sample); return;
            }
            const active = document.activeElement;
            const style = getComputedStyle(active);
            const rect = active.getBoundingClientRect();
            let opaque = true;
            let unclipped = true;
            for (let e = active; e; e = e.parentElement) {
              const s = getComputedStyle(e), r = e.getBoundingClientRect();
              opaque &&= Number(s.opacity) >= .99;
              if (e !== active && /(hidden|clip|scroll|auto)/.test(s.overflowX + s.overflowY)) {
                unclipped &&= rect.left - 5 >= r.left && rect.right + 5 <= r.right
                  && rect.top - 5 >= r.top && rect.bottom + 5 <= r.bottom;
              }
            }
            const points = [[rect.left-4, rect.top], [rect.right+4, rect.top],
              [rect.left, rect.top-4], [rect.left, rect.bottom+4]];
            const uncovered = points.every(([x,y]) => {
              const hit = document.elementFromPoint(x,y);
              return hit && (hit === active || active.contains(hit) || hit.contains(active));
            });
            window.__keyboardOpening = {
              text: active.textContent.trim(), tag: active.tagName, role: active.getAttribute('role'),
              opaque, unclipped, uncovered, outline: style.outlineWidth,
              accessible: !active.closest('[aria-hidden=true], [inert]'),
              offset: style.outlineOffset, shadow: style.boxShadow,
              transition: style.transitionDuration,
              inside: rect.left-5 >= 0 && rect.top-5 >= 0 &&
                rect.right+5 <= innerWidth && rect.bottom+5 <= innerHeight,
              copies: [...document.querySelectorAll('button')].filter(e =>
                (e.textContent || '').includes('Copy path')).length,
            };
          };
          requestAnimationFrame(sample);
        }""",
        LEADING,
    )


@when("the owner opens tracker18 using {input}")
def open_tracker(context: Context, input: str) -> None:
    on = page(context)
    on.get_by_role("textbox", name="Project name", exact=True).fill("tracker18")
    offered = on.get_by_role("button", name="Open the project", exact=True)
    expect(offered).to_be_visible()
    expect(offered).to_be_enabled()
    if input == "pointer":
        offered.click()
    else:
        on.get_by_role("textbox", name="Project name", exact=True).press("Enter")


@then("the first painted reading focused the qualified leading line, fully opaque with its whole ring")
def first_frame_focus(context: Context) -> None:
    on = page(context)
    on.wait_for_function("() => window.__keyboardOpening !== null")
    observed = on.evaluate("() => window.__keyboardOpening")
    assert observed["copies"] > 0, "The opening must offer a later path-copy control."
    assert observed["text"] == LEADING, f"First painted focus: {observed}"
    assert observed["tag"] not in ("BUTTON", "A"), observed
    assert observed["role"] not in ("button", "link"), observed
    for property in ("opaque", "unclipped", "uncovered", "inside", "accessible"):
        assert observed[property], f"Incomplete first-frame focus treatment: {observed}"
    assert observed["outline"] == "3px" and observed["offset"] == "2px", observed
    assert "rgb(251, 251, 246)" in observed["shadow"], observed
    assert "0px 0px 0px 2px" in observed["shadow"], observed
    assert all(float(value.strip().removesuffix("s")) == 0
               for value in observed["transition"].split(",")), observed
    expect(leading_target(on)).to_be_focused()
    if context.keyboard_mode in ("pause on", "reduced motion"):
        context.execute_steps("Then no animation is running")


@then("Enter and Space on the leading reading line perform no action")
def reading_has_no_action(context: Context) -> None:
    on = page(context)
    before = on.locator("body").inner_text()
    on.keyboard.press("Enter")
    on.keyboard.press("Space")
    expect(leading_target(on)).to_be_focused()
    assert on.locator("body").inner_text() == before


@then("actual Tab and reverse Tab reach the offered reading controls before the header")
def keyboard_route(context: Context) -> None:
    on = page(context)
    on.evaluate("""() => {
      const headings = ['What waits on you', 'Running now', 'Where the project stands',
        'Seeds not yet picked', 'Walked so far'];
      const parts = headings.map(name => [...document.querySelectorAll('h1,h2,h3,h4,h5,h6')]
        .find(e => e.textContent.trim() === name)?.closest('section')).filter(Boolean);
      window.__keyboardRoute = parts.flatMap(part =>
        [...part.querySelectorAll('button, a[href], input')])
        .filter(e => !e.disabled && e.tabIndex >= 0 && e.getClientRects().length &&
          !e.closest('[inert]'));
    }""")
    count = on.evaluate("() => window.__keyboardRoute.length")
    assert count > 0, "The fixture offers no reading controls."
    for index in range(count):
        on.keyboard.press("Tab")
        assert on.evaluate("i => document.activeElement === window.__keyboardRoute[i]", index), index
    on.keyboard.press("Tab")
    assert on.evaluate("() => !!document.activeElement.closest('header, [role=banner]')")
    for index in reversed(range(count)):
        on.keyboard.press("Shift+Tab")
        assert on.evaluate("i => document.activeElement === window.__keyboardRoute[i]", index), index
    assert on.locator("[tabindex]").evaluate_all(
        "elements => elements.every(element => element.tabIndex <= 0)"
    ), "A positive tabindex changes the reading order."


@then("the list is closed and the qualified leading reading line has focus")
def list_success_focus(context: Context) -> None:
    on = page(context)
    expect(on.get_by_role("textbox", name="Project name", exact=True)).to_have_count(0)
    expect(leading_target(on)).to_be_focused()


@when("the owner focuses the surviving {target} and notes scroll")
def focus_survivor(context: Context, target: str) -> None:
    on = page(context)
    on.set_viewport_size({"width": 320, "height": 400})
    if target == "reading line":
        line = leading_target(on)
        line.focus()
    else:
        on.get_by_role("button", name="Copy path", exact=True).first.focus()
    on.evaluate("""() => {
      scrollTo(0, 100);
      window.__keyboardSurvivor = {element: document.activeElement, x: scrollX, y: scrollY};
    }""")
    assert on.evaluate("() => scrollY > 0"), "The retention fixture must exercise nonzero scroll."


@then("the surviving keyboard target and scroll are unchanged")
def survivor_unchanged(context: Context) -> None:
    observed = page(context).evaluate("""() => {
      const before = window.__keyboardSurvivor;
      return {same: before.element === document.activeElement && before.element.isConnected,
        x: scrollX === before.x, y: scrollY === before.y};
    }""")
    assert all(observed.values()), observed


@when("connection announcements are watched")
def watch_announcements(context: Context) -> None:
    page(context).evaluate("""() => {
      window.__keyboardAnnouncements = [];
      const last = new WeakMap();
      new MutationObserver(() => {
        for (const e of document.querySelectorAll('[role=status], [role=alert], [aria-live]')) {
          if (e.getAttribute('aria-live') === 'off') continue;
          const text = e.textContent.trim();
          if (text && text !== last.get(e)) window.__keyboardAnnouncements.push(text);
          last.set(e, text);
        }
      }).observe(document.body, {subtree: true, childList: true, characterData: true});
    }""")


@then("a connection {outcome} announcement names the affected instance")
def connection_announcement(context: Context, outcome: str) -> None:
    pattern = (r"lost|cannot|can't|could not|couldn't|unreachable|disconnected" if outcome == "loss"
               else r"again|recover|\bconnected\b")
    on = page(context)
    try:
        on.wait_for_function("""pattern => window.__keyboardAnnouncements.some(text =>
          /host/i.test(text) && /journey|server/i.test(text) && new RegExp(pattern, 'i').test(text))
        """, arg=pattern)
    except BrowserTimeout as error:
        observed = on.evaluate("() => window.__keyboardAnnouncements")
        raise AssertionError(
            f"No contextual connection {outcome} announcement; observed: {observed}"
        ) from error
    # Recovery must be a later event, never a match against the earlier loss.
    on.evaluate("() => { window.__keyboardAnnouncements = []; }")
