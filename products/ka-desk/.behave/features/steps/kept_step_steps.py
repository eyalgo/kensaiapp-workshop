"""The steps of the scenarios in which ka-desk keeps the steps of the change in flight it has seen
running while a project is open, and shows the ones the walk has gone past as done: one blue stone
with no ball in the scene (the change's spec, CP-672 to CP-696). The word beside the change's name,
and the step lines only a screen reader is given, are read by `features/steps/change_place_steps.py`.

Each reaches ka-desk through its test build's page in headless Chromium (`features/ka_desk.py`),
with the instance's KensaiApp core holding a scripted journey server
(`features/journey_server_fixture.py`). The steps that read the stones are
`features/steps/kept_stone_steps.py`'s. A step names the word `done`, which the spec fixes, and
otherwise only the names the scripted server gives.
"""

from __future__ import annotations

import time

from behave import then, when
from behave.runner import Context
from change_marks import announced_holding
from journey_server_fixture import ScriptedServer
from kept_step_page import DONE
from motion_context import page


def server(context: Context) -> ScriptedServer:
    scripted = getattr(context, "scripted_server", None)
    assert scripted is not None, "No instance's core holds a scripted journey server."
    return scripted


# ---------------------------------------------------------------------------------------------
# When


@when('the scripted journey server now reads a change with no name as running for "{project}"')
def server_now_reads_nameless_change(context: Context, project: str) -> None:
    context.changed_at = time.monotonic()
    server(context).set_change(project, status="running", change=None, steps=[])


# ---------------------------------------------------------------------------------------------
# Then


@then('nothing on the page announces "done"')
def nothing_announces_done(context: Context) -> None:
    found = announced_holding(page(context), DONE)
    assert not found, f"A live region announces words that hold {DONE!r}: {found!r}"
