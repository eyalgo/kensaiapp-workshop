"""The steps of the scenarios in which the project view stands its parts in two straight columns
with the trail band at the bottom centre, or in one column below 960 CSS pixels wide and at 200%
text, and keeps every part and line inside the window with nothing drawn over it.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`). A
step finds a part of the project view by its heading, as a person reading the screen does, and
measures where the browser draws it, through the helpers of `features/steps/scene_and_frame_steps.py`.
"""

from __future__ import annotations

from behave import then
from behave.runner import Context
from change_place import part_names
from scene_and_frame_steps import (
    _tab_walk,
    all_boxes,
    page,
    part_boxes,
    part_facings,
    run_js,
    table_names,
    wait_for_parts,
    window_size,
)


# ---------------------------------------------------------------------------------------------
# Then — the frame


@then("these parts stand left of the window's centre, one above the next in this order")
def left_column(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    names = table_names(context, "part")
    boxes = part_boxes(on)
    centre = window_size(on)["width"] / 2
    for name in names:
        assert boxes[name]["right"] <= centre, (
            f"{name!r} does not stand left of the window's centre {centre}: it spans "
            f"{boxes[name]['left']} to {boxes[name]['right']}."
        )
    tops = [boxes[name]["top"] for name in names]
    assert all(later > earlier for earlier, later in zip(tops, tops[1:])), (
        f"The parts {names} do not stand one above the next: their tops are {tops}."
    )
    # Every part on the page, the four the view names or any other, so that a part the table does
    # not name cannot stand in the left column unseen.
    every = all_boxes(on)
    others = [name for name, found in every.items() if name not in names and found["right"] <= centre]
    assert not others, f"These parts also stand left of the window's centre: {others}."
    context.left_parts = names


@then('"{name}" stands right of the window\'s centre')
def right_column(context: Context, name: str) -> None:
    on = page(context)
    wait_for_parts(on)
    found = part_boxes(on)[name]
    centre = window_size(on)["width"] / 2
    assert found["left"] >= centre, (
        f"{name!r} does not stand right of the window's centre {centre}: it spans "
        f"{found['left']} to {found['right']}."
    )


@then(
    '"Walked so far" lies between the two columns, centred in the window within 1 CSS pixel, '
    "with its top below the window's middle"
)
def trail_band(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    boxes = part_boxes(on)
    size = window_size(on)
    band = boxes["Walked so far"]
    left_edge = max(boxes[name]["right"] for name in context.left_parts)
    right_edge = boxes["Where the project stands"]["left"]
    assert band["left"] >= left_edge - 1 and band["right"] <= right_edge + 1, (
        f"The trail band spans {band['left']} to {band['right']}, not between the columns, "
        f"which end at {left_edge} and begin at {right_edge}."
    )
    middle = (band["left"] + band["right"]) / 2
    assert abs(middle - size["width"] / 2) <= 1, (
        f"The trail band's centre is at {middle}, not within 1 CSS pixel of {size['width'] / 2}."
    )
    assert band["top"] > size["height"] / 2, (
        f"The trail band's top is at {band['top']}, not below the window's middle {size['height'] / 2}."
    )


@then("no part's text is mirrored")
def not_mirrored(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    for name, found in part_facings(on).items():
        assert found["z"] > 0 and found["m11"] > 0 and found["m22"] > 0, (
            f"{name!r} is drawn mirrored or facing away: {found}."
        )


@then("the parts' headings come in this order on the page")
def reading_order(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    names = table_names(context, "part")
    order = run_js(
        on,
        """
        const found = [];
        for (const heading of document.querySelectorAll('h1, h2, h3, h4, h5, h6, [role=heading]')) {
          const name = heading.textContent.trim();
          if (HEADINGS.includes(name) && heading.closest('section')) found.push(name);
        }
        return found;
        """,
    )
    assert order == names, f"The parts are read in the order {order}, not {names}."
    assert part_names(on) == names, f"The page's parts are {part_names(on)}, not {names}."
    owned = on.evaluate("() => document.querySelectorAll('[aria-owns], [aria-flowto]').length")
    assert owned == 0, "An element reorders what assistive technology reads with aria-owns or aria-flowto."


@then(
    "pressing Tab through the project view reaches the controls of these lines in this order, and no "
    "other control of a part"
)
def tab_order(context: Context) -> None:
    on = page(context)
    assert context.table is not None
    wanted = [(row["part"], row["line"]) for row in context.table]
    # The walk starts where opening the project left the focus, before every control of the parts.
    found = [(stop["part"], stop["line"] or "") for stop in _tab_walk(on) if stop["part"] is not None]
    # A line's own words may go on after those the table gives, with the path its control copies.
    assert len(found) == len(wanted) and all(
        part == wanted_part and line.startswith(wanted_line)
        for (part, line), (wanted_part, wanted_line) in zip(found, wanted)
    ), f"Tab reaches the controls of the parts' lines in the order {found}, not {wanted}."


@then("these parts each lie wholly inside the window, and the screen has not been scrolled")
def parts_fit(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    on.evaluate("() => window.scrollTo(0, 0)")
    boxes = part_boxes(on)
    size = window_size(on)
    for name in table_names(context, "part"):
        found = boxes[name]
        assert (
            found["left"] >= 0
            and found["top"] >= 0
            and found["right"] <= size["width"]
            and found["bottom"] <= size["height"]
        ), f"{name!r} does not lie wholly inside the {size} window: {found}."


_LINE_BOX_JS = """(argument) => {
    const section = [...document.querySelectorAll('section')]
        .find((part) => [...part.children].some((child) => /^H[1-6]$/.test(child.tagName)
            && child.textContent.trim() === argument.heading));
    if (!section) return null;
    const items = [...section.querySelectorAll('li')]
        .filter((li) => li.textContent.includes(argument.text))
        .filter((li) => ![...li.querySelectorAll('li')].some((inner) => inner.textContent.includes(argument.text)));
    if (items.length === 0) return null;
    const box = items[0].getBoundingClientRect();
    return {left: box.left, top: box.top, right: box.right, bottom: box.bottom};
}"""


@then('the line "{text}" in "{heading}" lies wholly inside the window, and the screen has not been scrolled')
def line_fits(context: Context, text: str, heading: str) -> None:
    on = page(context)
    wait_for_parts(on)
    on.evaluate("() => window.scrollTo(0, 0)")
    found = on.evaluate(_LINE_BOX_JS, {"heading": heading, "text": text})
    assert found is not None, f"{heading!r} draws no line that reads {text!r}."
    size = window_size(on)
    assert (
        found["left"] >= 0
        and found["top"] >= 0
        and found["right"] <= size["width"]
        and found["bottom"] <= size["height"]
    ), f"The line {text!r} in {heading!r} does not lie wholly inside the {size} window: {found}."


@then("the parts stand in one column, one above the next in this order")
def one_column(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    names = table_names(context, "part")
    assert part_names(on) == names, f"The page's parts are {part_names(on)}, not {names}."
    boxes = part_boxes(on)
    for earlier, later in zip(names, names[1:]):
        assert boxes[later]["top"] >= boxes[earlier]["bottom"] - 1, (
            f"{later!r} does not stand below {earlier!r}: {boxes[earlier]} and {boxes[later]}."
        )


@then("every line and control of the parts lies inside the window's width, uncut")
def lines_uncut(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    found = run_js(
        on,
        """
        const wrong = [];
        for (const name of HEADINGS) {
          const section = partNamed(name);
          for (const el of section.querySelectorAll('h1, h2, h3, h4, h5, h6, li, p, button')) {
            if (!drawn(el)) continue;
            const r = el.getBoundingClientRect();
            if (r.left < -0.5 || r.right > innerWidth + 0.5) {
              wrong.push(`${name}: ${el.textContent.trim().slice(0, 60)} spans ${Math.round(r.left)} to ${Math.round(r.right)}`);
            } else if (el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).overflowX !== 'visible') {
              wrong.push(`${name}: ${el.textContent.trim().slice(0, 60)} is cut`);
            }
          }
        }
        return wrong;
        """,
    )
    assert not found, f"Lines or controls lie outside the window's width, or are cut: {found[:10]}"


@then("no part's line or control has anything drawn over it")
def nothing_over_lines(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    found = run_js(
        on,
        """
        const wrong = [];
        for (const name of HEADINGS) {
          const section = partNamed(name);
          for (const el of section.querySelectorAll('h1, h2, h3, h4, h5, h6, li, p, button')) {
            if (!drawn(el)) continue;
            const r = el.getBoundingClientRect();
            const x = r.left + r.width / 2, y = r.top + r.height / 2;
            if (y < 0 || y >= innerHeight || x < 0 || x >= innerWidth) continue;
            if (!inside(el, x, y)) {
              const hit = document.elementFromPoint(x, y);
              wrong.push(`${name}: ${el.textContent.trim().slice(0, 60)} lies under ${hit ? hit.outerHTML.slice(0, 100) : 'nothing'}`);
            }
          }
        }
        return wrong;
        """,
    )
    assert not found, f"Something is drawn over a part's line or control: {found[:10]}"


@then("each control Tab reaches lies wholly inside the window, with nothing drawn over it")
def focused_unobscured(context: Context) -> None:
    on = page(context)
    wait_for_parts(on)
    size = window_size(on)
    stops = _tab_walk(on)
    assert stops, "Tab reaches no control."
    wrong = []
    for stop in stops:
        found = stop["box"]
        outside = (
            found["left"] < -0.5
            or found["top"] < -0.5
            or found["right"] > size["width"] + 0.5
            or found["bottom"] > size["height"] + 0.5
        )
        if outside:
            wrong.append(f"{stop['html']} lies outside the window: {found}")
        elif stop["covered"]:
            wrong.append(f"{stop['html']} has something drawn over it")
    assert not wrong, f"Focused controls are hidden: {wrong[:10]}"
