"""Unit tests of the description of an element a step looks for (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
is the rule: a target holds what a step looks for and no library's type, so the same description is
read by both adapters, and nothing is looked up here. The words a target gives for a failure are
the ones the Content Editor fixed, asserted whole.
"""

from __future__ import annotations

import pytest

from tests.e2e.targets import CSS, LABEL, ROLE, TargetKind, css, label, role


def test_each_constructor_builds_its_kind_of_target():
    by_selector = css("main b")
    by_role = role("button", "Create")
    by_label = label("Project name")
    assert (by_selector.kind, by_selector.text, by_selector.role) == (CSS, "main b", None)
    assert (by_role.kind, by_role.text, by_role.role) == (ROLE, "Create", "button")
    assert (by_label.kind, by_label.text, by_label.role) == (LABEL, "Project name", None)
    assert by_selector.scope is None and by_role.scope is None and by_label.scope is None


def test_the_kind_constants_are_the_members_of_one_enum():
    assert [CSS, ROLE, LABEL] == list(TargetKind)


def test_a_link_is_built_with_the_link_role():
    assert role("link", "Projects").role == "link"


@pytest.mark.parametrize("refused", ["checkbox", "heading", "", "Button"])
def test_role_refuses_a_role_other_than_button_and_link(refused):
    with pytest.raises(ValueError):
        role(refused, "Create")


def test_within_keeps_both_the_target_and_its_scope():
    inner = css("li")
    outer = css("ul.project-list")
    scoped = inner.within(outer)
    assert scoped.kind == CSS
    assert scoped.text == "li"
    assert scoped.scope == outer


def test_within_leaves_the_target_it_was_called_on_unchanged():
    inner = css("li")
    inner.within(css("ul"))
    assert inner.scope is None


def test_a_target_is_frozen():
    with pytest.raises(AttributeError):
        css("main").text = "other"  # type: ignore[misc]


def test_two_targets_built_the_same_way_are_equal():
    assert role("button", "Create") == role("button", "Create")
    assert role("button", "Create") != role("link", "Create")


@pytest.mark.parametrize(
    ("target", "words"),
    [
        (css("main b"), "element that the selector 'main b' finds"),
        (css("#name"), "element that the selector '#name' finds"),
        (
            role("button", "Create"),
            "visible button whose name contains 'Create' in any letter case",
        ),
        (
            role("link", "Projects"),
            "visible link whose name contains 'Projects' in any letter case",
        ),
        (
            label("Project name"),
            "visible field whose label contains 'Project name' in any letter case",
        ),
        (css(" spaced "), "element that the selector ' spaced ' finds"),
    ],
)
def test_describe_names_the_selector_the_role_and_name_or_the_label(target, words):
    assert target.describe() == words


def test_describe_reads_a_scope_outward():
    target = css("li").within(css("ul.project-list"))
    assert target.describe() == (
        "element that the selector 'li' finds inside any element that the selector "
        "'ul.project-list' finds"
    )


def test_describe_reads_a_scope_that_is_itself_scoped_outward_again():
    target = role("link", "Open").within(css("li").within(css("ul")))
    assert target.describe() == (
        "visible link whose name contains 'Open' in any letter case inside any element that the "
        "selector 'li' finds inside any element that the selector 'ul' finds"
    )


@pytest.mark.parametrize(
    ("target", "selectors"),
    [
        (
            role("button", "Create"),
            (
                "button",
                "input[type=button]",
                "input[type=submit]",
                "input[type=reset]",
                "input[type=image]",
                "[role=button]",
            ),
        ),
        (role("link", "Projects"), ("a[href]", "area[href]", "[role=link]")),
        (label("Project name"), ("input", "select", "textarea", "[role=textbox]")),
        (css("main b"), ("main b",)),
    ],
)
def test_candidates_for_a_button_a_link_and_a_label_are_the_selectors_of_the_elements_that_can_be_it(
    target, selectors
):
    assert target.candidates == selectors
