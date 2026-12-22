"""A KensaiApp core whose journey server is scripted, and what the scenario tells that server.

The core folder holds the pair a KensaiApp core holds, `tools/locked_python.sh` and
`mcp/kensaiapp_server.py`. Its `tools/locked_python.sh` runs `scripted_journey_server.py`, beside
this file, with the scenario's control folder, and hands it every argument it was given. So when
ka-desk starts the core's server through the core's own start line, the server it starts is the
scripted one, and nothing of the machine's own KensaiApp is read or run (NFDR § 9, "A test reads
nothing of the machine").

The control folder sits outside the core and outside every instance, in the scenario's scratch
folder, so that what the server records is never a file in a core or an instance.
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path
from typing import Any

from scripted_journey_server import (
    READ_CHANGE_STEP,
    READ_JOURNEY,
    READ_WALK_STATES,
    READINGS,
    change_step_answer,
    walk_states_answer,
)

SERVER_PROGRAM = Path(__file__).resolve().parent / "scripted_journey_server.py"
CORE_ENTRIES = ("tools/locked_python.sh", "mcp/kensaiapp_server.py")


def _slug(name: str) -> str:
    return "".join(character if character.isalnum() else "-" for character in name.lower())


def letters(number: int) -> str:
    """A name for the number made of letters only, so that no digit of it is shown on the screen."""
    word = ""
    number += 1
    while number:
        number, remainder = divmod(number - 1, 26)
        word = chr(ord("a") + remainder) + word
    return word


def journey_answer() -> dict[str, Any]:
    return {
        "project": "{project}",
        "instance_root": "{instance_root}",
        "journey": "{instance_root}/system/projects/{project}/journey",
        "seed_picked": False,
        "seed_path": None,
        "stations": [],
        "trail": [],
        "open_stations": [],
    }


def station_path(name: str) -> str:
    return "{instance_root}/system/projects/{project}/journey/shukuba/" + _slug(name) + ".md"


def seed_path(name: str) -> str:
    return "{instance_root}/system/projects/{project}/journey/nemawashi/" + name + ".md"


class ScriptedServer:
    """What one scripted journey server answers, kept in its control folder."""

    def __init__(self, control: Path, instance: Path, core: Path) -> None:
        self.control = control
        self.instance = instance
        self.core = core
        self.tools: list[str] = list(READINGS)
        self.answers: dict[str, dict[str, dict[str, Any]]] = {}
        control.mkdir(parents=True, exist_ok=True)
        self.save()

    # --- the core

    def write_core(self) -> None:
        for entry in CORE_ENTRIES:
            (self.core / entry).parent.mkdir(parents=True, exist_ok=True)
        launcher = self.core / "tools" / "locked_python.sh"
        launcher.write_text(
            "#!/bin/sh\n"
            "# A KensaiApp core's start line, for a scenario: it runs the scripted journey server.\n"
            f"exec '{sys.executable}' -I -u '{SERVER_PROGRAM}' '{self.control}' \"$0\" \"$@\"\n",
            encoding="utf-8",
        )
        launcher.chmod(0o755)
        (self.core / "mcp" / "kensaiapp_server.py").write_text(
            "# A KensaiApp core entry, for a scenario. The start line runs the scripted server.\n",
            encoding="utf-8",
        )

    # --- what the server answers

    def save(self) -> None:
        self._write("tools.json", self.tools)
        self._write("answers.json", self.answers)

    def _write(self, name: str, value: object) -> None:
        # Whole or not at all: the server never reads a half-written file.
        temporary = self.control / f".{name}.writing"
        temporary.write_text(json.dumps(value), encoding="utf-8")
        os.replace(temporary, self.control / name)

    def _answers_of(self, project: str) -> dict[str, dict[str, Any]]:
        return self.answers.setdefault(project, {})

    def journey(self, project: str) -> dict[str, Any]:
        """The data `read_journey` answers for the project, made known when it was not."""
        answers = self._answers_of(project)
        answer = answers.get(READ_JOURNEY)
        if answer is None or "data" not in answer:
            answer = {"data": journey_answer()}
            answers[READ_JOURNEY] = answer
        return answer["data"]

    def know(self, project: str) -> None:
        self.journey(project)
        self.save()

    def set_answer(self, project: str, tool: str, answer: dict[str, Any]) -> None:
        delay = self._answers_of(project).get(tool, {}).get("delay")
        if delay is not None and "delay" not in answer:
            answer = {**answer, "delay": delay}
        self._answers_of(project)[tool] = answer
        self.save()

    def set_delay(self, project: str, tool: str, seconds: float) -> None:
        answers = self._answers_of(project)
        if tool not in answers:
            if tool == READ_JOURNEY:
                self.journey(project)
            elif tool == READ_CHANGE_STEP:
                answers[tool] = {"data": change_step_answer()}
            else:
                answers[tool] = {"data": walk_states_answer()}
        answers[tool]["delay"] = seconds
        self.save()

    def set_walks_running(self, project: str, running: dict[str, list[dict]]) -> None:
        self.set_answer(project, READ_WALK_STATES, {"data": walk_states_answer(running)})

    def set_change(self, project: str, **fields: Any) -> None:
        self.set_answer(project, READ_CHANGE_STEP, {"data": change_step_answer(**fields)})

    # --- the server's own state

    def _flag(self, name: str, on: bool) -> None:
        path = self.control / name
        if on:
            path.write_text("", encoding="utf-8")
        elif path.exists():
            path.unlink()

    def set_down(self, on: bool) -> None:
        self._flag("down", on)

    def set_hanging(self, on: bool) -> None:
        self._flag("hang", on)

    # --- what the server recorded

    def _records(self, name: str) -> list[dict[str, Any]]:
        path = self.control / name
        if not path.exists():
            return []
        entries = []
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                entries.append(json.loads(line))
        return entries

    def starts(self) -> list[dict[str, Any]]:
        return self._records("starts.jsonl")

    def calls(self) -> list[dict[str, Any]]:
        return self._records("calls.jsonl")

    def tool_calls(self) -> list[dict[str, Any]]:
        found = []
        for call in self.calls():
            if call.get("method") == "tools/call" and isinstance(call.get("params"), dict):
                found.append(call["params"])
        return found

    # --- the paths the answers name, as ka-desk shows them

    def shown(self, text: str, project: str) -> str:
        return text.replace("{instance_root}", str(self.instance)).replace("{project}", project)
