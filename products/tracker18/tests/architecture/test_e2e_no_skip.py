"""Layer-6 walk that holds the end-to-end harness to no skip, keyed to any browser.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 is the rule: a leg whose browser cannot start
fails and does not skip, so no module under `tests/e2e/` skips or marks as an expected failure a
test, a leg or a parameter. Every end-to-end test runs once for each leg, so any skip counts as
keyed to a browser. The one thing let through is a skip whose condition names Safari and checks
that the platform is not macOS, because Safari off macOS is not a leg a run can drive. The walk
reads every module as a syntax tree through the shared reader, and each case plants a copy under a
temporary directory to show the walk can fail.
"""

from __future__ import annotations

import ast
from collections.abc import Callable
from pathlib import Path

import pytest

from tests.conftest import Module

SKIPPING_NAMES = ("skip", "skipif", "xfail", "importorskip")
SKIP_IF = "skipif"
SAFARI = "safari"
MAC_NAMES = ("darwin", "mac")


# <walk>
def _condition_text(call: ast.Call) -> str:
    condition = call.args[0] if call.args else None
    for keyword in call.keywords:
        if keyword.arg == "condition":
            condition = keyword.value
    return ast.unparse(condition).lower() if condition is not None else ""


def _skips_safari_off_macos(call: ast.Call) -> bool:
    """True for a `skipif` whose condition names Safari and says the platform is not macOS."""
    func = call.func
    if not (isinstance(func, ast.Attribute) and func.attr == SKIP_IF):
        return False
    text = _condition_text(call)
    says_not_mac = any(name in text for name in MAC_NAMES) and ("!=" in text or "not " in text)
    return SAFARI in text and says_not_mac


def _marks_of_a_parameter(call: ast.Call) -> bool:
    func = call.func
    named_param = isinstance(func, ast.Attribute) and func.attr == "param"
    named_param = named_param or (isinstance(func, ast.Name) and func.id == "param")
    return named_param and any(keyword.arg == "marks" for keyword in call.keywords)


def findings(modules: list[Module]) -> list[str]:
    """One finding for each skip, expected failure or marked parameter under `tests/e2e/`."""
    found: list[str] = []
    for module in modules:
        place = module.path.as_posix()
        allowed = {
            id(node.func)
            for node in ast.walk(module.tree)
            if isinstance(node, ast.Call) and _skips_safari_off_macos(node)
        }
        for node in ast.walk(module.tree):
            if isinstance(node, ast.Attribute) and node.attr in SKIPPING_NAMES:
                if id(node) not in allowed:
                    found.append(f"{place}:{node.lineno}: uses {node.attr}")
            elif isinstance(node, ast.Name) and node.id in SKIPPING_NAMES:
                found.append(f"{place}:{node.lineno}: uses {node.id}")
            elif isinstance(node, ast.Call) and _marks_of_a_parameter(node):
                found.append(f"{place}:{node.lineno}: marks a parameter")
    return found


# </walk>


def planted(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    target = root / "tests" / "e2e" / "planted.py"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return findings(end_to_end_walk_of(root).modules())


def test_the_harness_as_it_stands_passes(end_to_end_walk_of: Callable) -> None:
    assert findings(end_to_end_walk_of().modules()) == []


def test_a_planted_skipif_keyed_to_firefox_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.skipif(BROWSER == "Firefox", reason="not here")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_pytest_skip_call_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = 'import pytest\n\ndef test_x():\n    pytest.skip("no browser")\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skip_marker_and_an_imported_skip_fail(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    marker = "import pytest\n\n@pytest.mark.skip\ndef test_x():\n    pass\n"
    imported = 'from pytest import skip\n\ndef test_x():\n    skip("no browser")\n'
    assert planted(end_to_end_walk_of, tmp_path, marker)
    assert planted(end_to_end_walk_of, tmp_path, imported)


def test_a_planted_xfail_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = "import pytest\n\n@pytest.mark.xfail\ndef test_x():\n    pass\n"
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_param_with_a_skip_mark_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.parametrize("leg", [pytest.param("Safari", marks=pytest.mark.skip)])\n'
        "def test_x(leg):\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skip_of_safari_off_macos_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import sys\nimport pytest\n\n"
        '@pytest.mark.skipif(LEG == "Safari" and sys.platform != "darwin", reason="a Mac only")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source) == []


@pytest.mark.parametrize(
    "condition",
    [
        pytest.param(
            'LEG != "Safari" and sys.platform == "darwin"', id="every-leg-but-safari-on-a-mac"
        ),
        pytest.param('LEG == "Safari" or sys.platform != "darwin"', id="every-leg-off-a-mac"),
    ],
)
def test_a_planted_skip_that_is_not_safari_off_macos_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, condition: str
) -> None:
    source = (
        "import sys\nimport pytest\n\n"
        f'@pytest.mark.skipif({condition}, reason="not wanted")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skip_naming_safari_but_no_platform_check_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.skipif(LEG == "Safari", reason="not wanted")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())
