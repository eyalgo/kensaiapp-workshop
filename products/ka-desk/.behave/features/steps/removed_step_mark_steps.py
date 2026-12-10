"""Read CP-504's removal line from the browser, without fixing the content seat's words.

An addition mark on a surviving line cannot stand in for the separate removal line: the
scenario deliberately removes steps while keeping the change and walk, whose lines are not
new. Only the unnamed line at the end of the part may carry the mark.
"""

from __future__ import annotations

from behave import then
from behave.runner import Context
from change_marks import carries_mark, line_texts
from motion_context import NEW_THING_TIMEOUT_MS, page
from motion_page import wait_until


@then(
    '"Running now" ends with exactly one unnamed removal line marked "· just now", naming none of'
)
def running_ends_with_one_removal_line(context: Context) -> None:
    assert_removal_line(context, removed_step=None)


@then(
    '"Running now" no longer shows "{removed_step}" and ends with exactly one unnamed removal line '
    'marked "· just now", naming none of'
)
def running_after_step_leaves(context: Context, removed_step: str) -> None:
    assert_removal_line(context, removed_step=removed_step)


def assert_removal_line(context: Context, *, removed_step: str | None) -> None:
    on = page(context)

    def marked() -> list[str]:
        return [line for line in line_texts(on, "Running now") if carries_mark(line, "just now")]

    wait_until(
        lambda: len(marked()) == 1 and (
            removed_step is None or not any(
                removed_step in line for line in line_texts(on, "Running now")
            )
        ),
        NEW_THING_TIMEOUT_MS,
        lambda: f"Expected one removal line, found {line_texts(on, 'Running now')!r}",
    )
    lines = line_texts(on, "Running now")
    removal = marked()[0]
    assert lines[-1] == removal, f"The removal line does not end Running now: {lines!r}"
    assert context.table is not None
    for row in context.table:
        name = row["name"]
        assert name.casefold() not in removal.casefold(), (
            f"The removal line names {name!r}: {removal!r}"
        )
