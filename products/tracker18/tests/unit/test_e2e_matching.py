"""Unit tests of the text comparisons the carried end-to-end checks make (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
is the rule: the comparisons are plain text and no browser, so the same comparison decides a step
in every leg and is proved without one.
"""

from __future__ import annotations

import pytest

from tests.e2e.matching import contains_text, has_text, name_matches, normalized

NO_BREAK_SPACE = chr(0xA0)


@pytest.mark.parametrize(
    ("raw", "expected"),
    [
        ("  Alpha  ", "Alpha"),
        ("Alpha  Beta", "Alpha Beta"),
        ("Alpha\tBeta\nGamma\r\n\r\nDelta", "Alpha Beta Gamma Delta"),
        ("\u200bAl\u200bpha\u200b", "Alpha"),
        (f"{NO_BREAK_SPACE}Alpha{NO_BREAK_SPACE}", "Alpha"),
        ("", ""),
        ("   ", ""),
    ],
)
def test_normalized_trims_collapses_whitespace_and_drops_zero_width_spaces(raw, expected):
    assert normalized(raw) == expected


def test_normalized_keeps_case_and_the_text_between_words():
    assert normalized(" Set  up CI ") == "Set up CI"


def test_has_text_holds_for_equal_text_once_normalised_and_is_case_sensitive():
    assert has_text("  Alpha  ", "Alpha")
    assert has_text("Alpha", " Alpha ")
    assert not has_text("Alpha", "alpha")


def test_has_text_does_not_hold_for_text_that_only_contains_the_other():
    assert not has_text("Alpha beta", "Alpha")
    assert not has_text("Alpha", "Alpha beta")


def test_contains_text_holds_both_ways_once_normalised():
    assert contains_text("Set up   CI for the team", " up CI ")
    assert contains_text("Alpha", "Alpha")
    assert not contains_text("Alpha", "Alpha beta")
    assert not contains_text("Alpha", "alpha")


def test_contains_text_holds_for_an_empty_expected_text():
    assert contains_text("Alpha", "")


def test_name_matches_ignores_case_and_accepts_a_contained_name():
    assert name_matches("Create project", "create")
    assert name_matches("  Create   project ", "CREATE PROJECT")
    assert name_matches("Create", "Create")


def test_name_matches_refuses_a_name_that_is_not_contained():
    assert not name_matches("Create", "Create project")
    assert not name_matches("Projects", "Create")
