"""The steps of the scenarios in which every screen's header ends with the "Pause motion" control,
and the header, with the words beside the control, covers none of the project list's layer and
none of the focused control's ring.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
The control is the header's button named "Pause motion", as `features/motion_page.py` says.
"""

from __future__ import annotations


from behave import then
from behave.runner import Context
from motion_context import page, the_pause_control
from motion_page import MOTION_PAUSED, PAUSE_MOTION


@then('the header ends with the "Pause motion" control, which reads as not pressed, with no "Motion paused" beside it')
def header_ends_with_pause(context: Context) -> None:
    on = page(context)
    state = the_pause_control(on)
    assert PAUSE_MOTION in state["visible"], f"The control's visible label reads {state['visible']!r}."
    assert state["pressed"] == "false", f"The control's aria-pressed is {state['pressed']!r}."
    assert MOTION_PAUSED not in state["words"], f"The header reads {state['words']!r}."
    box = state["box"]
    assert box["width"] >= 44 and box["height"] >= 44, f"The control is {box['width']} by {box['height']}."
    found = on.evaluate(
        """(label) => {
            const header = document.querySelector('header, [role=banner]');
            const visible = (el) => { const r = el.getBoundingClientRect();
                                      return r.width > 0 && r.height > 0 && el.checkVisibility(); };
            const stops = [...header.querySelectorAll(
                'button, a[href], input, select, textarea, [tabindex]:not([tabindex="-1"])')]
              .filter(el => visible(el) && !el.disabled);
            const last = stops[stops.length - 1];
            const own = stops.find(el => (el.getAttribute('aria-label') || el.innerText || '').includes(label));
            const right = own.getBoundingClientRect().right;
            return {
              last: last === own,
              further: stops.filter(el => el !== own && el.getBoundingClientRect().right > right + 1)
                .map(el => el.outerHTML.slice(0, 100)),
              positive: [...document.querySelectorAll('[tabindex]')]
                .filter(el => Number(el.getAttribute('tabindex')) > 0).length,
            };
        }""",
        PAUSE_MOTION,
    )
    assert found["last"] and found["positive"] == 0, "The control is not the header's last keyboard stop."
    assert not found["further"], f"Header controls stand right of the control: {found['further']}"


@then('neither the header nor the words beside the "Pause motion" control cover the project list\'s field or lines')
def header_covers_nothing(context: Context) -> None:
    on = page(context)
    the_pause_control(on)
    found = on.evaluate(
        """() => {
            const header = document.querySelector('header, [role=banner]');
            const field = [...document.querySelectorAll('input')]
              .find(el => !header.contains(el) && el.getBoundingClientRect().width > 0);
            if (!field) return ['no field of the project list is drawn'];
            const layer = field.closest('[role=dialog], dialog, section, aside, nav, form') || field.parentElement;
            const wrong = [];
            for (const el of [field, ...layer.querySelectorAll('li, h1, h2, h3, p, button')]) {
              if (header.contains(el)) continue;
              const r = el.getBoundingClientRect();
              if (r.width <= 0 || r.height <= 0) continue;
              const x = r.left + Math.min(r.width / 2, 20), y = r.top + r.height / 2;
              if (y < 0 || y >= innerHeight || x < 0 || x >= innerWidth) continue;
              const hit = document.elementFromPoint(x, y);
              if (hit && header.contains(hit)) wrong.push((el.textContent || el.outerHTML).trim().slice(0, 60));
            }
            return wrong;
        }"""
    )
    assert not found, f"The header covers the project list's content: {found}"


@then('the focused "Pause motion" control and the ring around it lie wholly inside the window, with nothing drawn over them')
def pause_focus_visible(context: Context) -> None:
    on = page(context)
    the_pause_control(on)
    found = on.evaluate(
        """(label) => {
            const el = document.activeElement;
            if (!el || !(el.getAttribute('aria-label') || el.innerText || '').includes(label)) {
              return ['focus is not on the control'];
            }
            const r = el.getBoundingClientRect();
            const ring = 4;
            const wrong = [];
            if (r.left - ring < 0 || r.top - ring < 0 || r.right + ring > innerWidth || r.bottom + ring > innerHeight) {
              wrong.push(`the control and its ring lie outside the window: ${JSON.stringify(r)}`);
            }
            const header = el.closest('header, [role=banner]');
            const points = [];
            for (const fx of [0, 0.5, 1]) for (const fy of [0, 0.5, 1]) {
              points.push([r.left + r.width * fx + (fx === 0 ? -2 : fx === 1 ? 2 : 0),
                           r.top + r.height * fy + (fy === 0 ? -2 : fy === 1 ? 2 : 0)]);
            }
            for (const [x, y] of points) {
              const hit = document.elementFromPoint(x, y);
              if (!hit || !(hit === el || el.contains(hit) || (header && header.contains(hit)))) {
                wrong.push(`(${Math.round(x)}, ${Math.round(y)}) shows ${hit ? hit.outerHTML.slice(0, 80) : 'nothing'}`);
              }
            }
            return wrong;
        }""",
        PAUSE_MOTION,
    )
    assert not found, f"The focused control or its ring is hidden: {found}"
