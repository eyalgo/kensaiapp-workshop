"""Layer-6 walk that holds every click of the end-to-end harness to a library pointer press.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-89 is the rule: every leg clicks as a pointer press at
its target, made by its own library, and no adapter and no test puts a dispatched event, a forced
click, a key or a script that clicks in place of that press. The walk reads every module under
`tests/e2e/` as a syntax tree through the shared reader, and runs nothing. It fails, naming the file
and line, on a Playwright `dispatch_event` call, on `force=True` on any call, on an adapter's
`click` that calls anything but its library's pointer click, and on a script that calls a click or
dispatches a pointer, mouse or click event. Every string a module holds is read as a script, a
docstring included. Each case plants a copy under a temporary directory to show the walk can fail.
"""

from __future__ import annotations

from collections.abc import Callable
from pathlib import Path

import pytest

from tests.conftest import Module


# <walk>
def findings(modules: list[Module]) -> list[str]:
    """One finding for each click under `tests/e2e/` that is not a library pointer press."""
    return []


# </walk>


def planted(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    target = root / "tests" / "e2e" / "planted.py"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return findings(end_to_end_walk_of(root).modules())


def test_the_harness_as_it_stands_passes(end_to_end_walk_of: Callable) -> None:
    assert findings(end_to_end_walk_of().modules()) == []


def test_a_planted_dispatch_event_call_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = 'def press(locator):\n    locator.dispatch_event("click")\n'
    found = planted(end_to_end_walk_of, tmp_path, source)
    assert len(found) == 1
    assert found[0].startswith("tests/e2e/planted.py:2:")


@pytest.mark.parametrize(
    "call",
    [
        pytest.param("locator.click(force=True)", id="on-a-click"),
        pytest.param('locator.fill("text", force=True)', id="on-a-fill"),
    ],
)
def test_a_planted_force_true_on_a_click_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, call: str
) -> None:
    source = f"def press(locator):\n    {call}\n"
    found = planted(end_to_end_walk_of, tmp_path, source)
    assert len(found) == 1
    assert found[0].startswith("tests/e2e/planted.py:2:")


def test_a_planted_adapter_click_that_runs_a_script_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "from tests.e2e.pages import BrowserSession\n\n"
        "class Adapter(BrowserSession):\n"
        "    def click(self, target):\n"
        '        self._run_on_one(target, "return 1;")\n'
    )
    found = planted(end_to_end_walk_of, tmp_path, source)
    assert len(found) == 1
    assert found[0].startswith("tests/e2e/planted.py:5:")


@pytest.mark.parametrize(
    "line",
    [
        pytest.param('self.press(target, "Enter")', id="a-press"),
        pytest.param('self._acting(target, lambda locator: locator.press("Enter"))', id="a-key"),
        pytest.param('self._on_one(target, lambda element: element.send_keys("x"))', id="send"),
        pytest.param("self._on_one(target, lambda element: element.click(1))", id="with-argument"),
    ],
)
def test_a_planted_adapter_click_that_presses_enter_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, line: str
) -> None:
    source = (
        "import pages\n\n"
        "class Adapter(pages.BrowserSession):\n"
        "    def click(self, target):\n"
        f"        {line}\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_the_ports_own_click_is_no_adapters_click(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "class BrowserSession:\n    def click(self, target):\n        raise NotImplementedError()\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_an_adapter_click_through_the_one_match_helper_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "from tests.e2e.pages import BrowserSession\n\n"
        "class Selenium(BrowserSession):\n"
        "    def click(self, target):\n"
        "        self._on_one(target, lambda element: element.click())\n\n"
        "class Playwright(BrowserSession):\n"
        "    def click(self, target):\n"
        "        self._acting(target, lambda locator: locator.click())\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_script_that_calls_click_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'CLICKING = "arguments[0].click();"\n'
    found = planted(end_to_end_walk_of, tmp_path, source)
    assert len(found) == 1
    assert found[0].startswith("tests/e2e/planted.py:1:")


@pytest.mark.parametrize(
    "script",
    [
        pytest.param("el.dispatchEvent(new MouseEvent('mousedown'));", id="mouse-event"),
        pytest.param("el.dispatchEvent(new PointerEvent('pointerdown'));", id="pointer-event"),
        pytest.param("el.dispatchEvent(new Event('click'));", id="click-event"),
        pytest.param("el.dispatchEvent(new CustomEvent('pointerup'));", id="custom-pointer"),
        pytest.param("el.dispatchEvent(new Event('mouseover'));", id="mouse-family"),
        pytest.param("el.dispatchEvent(new WheelEvent('wheel'));", id="wheel-event"),
        pytest.param("el.dispatchEvent(new DragEvent('drag'));", id="drag-event"),
        pytest.param("el.dispatchEvent(new Event('auxclick'));", id="auxclick"),
    ],
)
def test_a_planted_script_that_dispatches_a_mouse_pointer_or_click_event_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, script: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, f'SCRIPT = "{script}"\n')


def test_a_planted_script_split_across_literals_is_read_whole(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    joined = 'SCRIPT = "el.dispatchEvent(new Ev" + "ent(\'dbl" + "click\'));"\n'
    built = (
        "flag = True\n"
        "SCRIPT = f\"el.dispatchEvent(new Event('contextmenu', {{bubbles: {flag}}}));\"\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, joined)
    assert planted(end_to_end_walk_of, tmp_path, built)


@pytest.mark.parametrize(
    "script",
    [
        pytest.param("event = document.createEvent('MouseEvents');", id="create-event"),
        pytest.param("event.initMouseEvent('click', true, true);", id="init-mouse-event"),
    ],
)
def test_a_planted_create_event_of_a_mouse_kind_and_init_mouse_event_fail(
    end_to_end_walk_of: Callable, tmp_path: Path, script: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, f'SCRIPT = "{script}"\n')


def test_a_planted_docstring_that_holds_a_click_call_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = '"""Press the button with button.click() in the page."""\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


@pytest.mark.parametrize(
    "script",
    [
        pytest.param(
            "el.dispatchEvent(new Event('input', {bubbles: true}));"
            "el.dispatchEvent(new Event('change', {bubbles: true}));",
            id="input-and-change",
        ),
        pytest.param("el.focus(); el.dispatchEvent(new FocusEvent('focus'));", id="focus"),
        pytest.param("el.dispatchEvent(new KeyboardEvent('keydown', {key: 'a'}));", id="keyboard"),
    ],
)
def test_a_script_that_dispatches_only_input_and_change_passes(
    end_to_end_walk_of: Callable, tmp_path: Path, script: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, f'SCRIPT = "{script}"\n') == []


def test_an_address_ending_force_true_and_a_click_listener_pass(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    address = 'ADDRESS = "/containers/abc?force=true"\n'
    listener = (
        "SCRIPT = \"button.addEventListener('click', (event) => { window.seen = true; });\"\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, address) == []
    assert planted(end_to_end_walk_of, tmp_path, listener) == []


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())
