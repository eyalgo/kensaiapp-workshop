"""The step that says what the missing-tools screen offers: no move and no answer, only "Check again",
copying KensaiApp's address and the header's "Pause motion", which every screen's header carries.

It reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`).
"""

from __future__ import annotations

from behave import then
from behave.runner import Context
from motion_context import page
from motion_page import PAUSE_MOTION
from playwright.sync_api import Page, expect

CHECK_AGAIN = "Check again"


def visible_button_names(on: Page) -> list[str]:
    buttons = on.get_by_role("button")
    return [
        buttons.nth(index).evaluate(
            "element => (element.getAttribute('aria-label') || element.innerText).trim()"
        )
        for index in range(buttons.count())
        if buttons.nth(index).is_visible()
    ]


@then('the screen offers no move and no answer, only "Check again", copying and the header\'s "Pause motion"')
def no_move_no_answer(context: Context) -> None:
    on = page(context)
    for role in ("textbox", "searchbox", "combobox", "spinbutton"):
        expect(on.get_by_role(role)).to_have_count(0)
    others = [
        name
        for name in visible_button_names(on)
        if name not in (CHECK_AGAIN, PAUSE_MOTION) and "copy" not in name.lower()
    ]
    assert not others, f"The screen offers controls beyond Check again, copying and Pause motion: {others}"
