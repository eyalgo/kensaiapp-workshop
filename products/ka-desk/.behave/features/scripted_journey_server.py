"""A scripted KensaiApp journey server, for ka-desk's scenarios.

It stands for the server a KensaiApp core starts through `tools/locked_python.sh
mcp/kensaiapp_server.py`, and speaks the same transport: the Model Context Protocol over standard
input and output, one JSON-RPC 2.0 message per line (NFDR QC-39). It answers `initialize`, `ping`,
`tools/list` and `tools/call`. Every tool it lists declares the input and output schemas the real
server declares for it, so an answer of any other shape is one the scenario chose to send.

It reads what it answers from a control folder the scenario writes, every time it answers, so the
scenario changes the answer while ka-desk runs. It is started with that folder as its first
argument, and every other argument is the one the core's start line was given.

The control folder holds:

- `tools.json` — the names of the tools the server lists, in order.
- `answers.json` — for each project name, for each tool, one answer: `{"data": {...}}`, the
  structured answer; `{"refusal": "..."}`, a refusal in those words; or `{"raw": "..."}`, a line
  written in place of the reply. An answer may also carry `"delay"`, the seconds to wait before it
  is sent. Every string of an answer has `{instance_root}` replaced by the call's `instance_root`
  and `{project}` by its `project`. A project with no answer for `read_journey` is refused as the
  real server refuses a project with no journey folder.
- `down` — while this file is there, a server process that starts exits at once, and a running one
  exits at its next request, as a lost server does.
- `hang` — while this file is there, the server answers nothing.
- `starts.jsonl` — the server adds one line for each start: its arguments, and whether `--role` and
  `KENSAIAPP_SEAT` were given, and the `PATH` it was given.
- `calls.jsonl` — the server adds one line for each request it reads.

The server writes nothing anywhere else.
"""

from __future__ import annotations

import json
import os
import sys
import threading
import time
from pathlib import Path

PROTOCOL_VERSIONS = ("2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25")

READ_JOURNEY = "read_journey"
READ_CHANGE_STEP = "read_change_step"
READ_WALK_STATES = "read_walk_states"
READINGS = (READ_JOURNEY, READ_CHANGE_STEP, READ_WALK_STATES)

_STRING = {"type": "string"}
_NULLABLE_STRING = {"type": ["string", "null"]}


def _array_of(properties: dict) -> dict:
    return {
        "type": "array",
        "items": {"type": "object", "properties": properties, "required": list(properties)},
    }


def _closed_object(properties: dict, *, nullable: bool = False) -> dict:
    return {
        "type": ["object", "null"] if nullable else "object",
        "properties": properties,
        "required": list(properties),
        "additionalProperties": False,
    }


def _required_object(properties: dict) -> dict:
    return {"type": "object", "properties": properties, "required": list(properties)}


INPUT_SCHEMA = {
    "type": "object",
    "properties": {"instance_root": _STRING, "project": _STRING},
    "required": ["project"],
    "additionalProperties": False,
}

OUTPUT_SCHEMAS = {
    READ_JOURNEY: _required_object(
        {
            "project": _STRING,
            "instance_root": _STRING,
            "journey": _STRING,
            "seed_picked": {"type": "boolean"},
            "seed_path": _NULLABLE_STRING,
            "stations": _array_of(
                {"name": _STRING, "ticked": {"type": "boolean"}, "path": _STRING}
            ),
            "trail": _array_of({"name": _STRING, "path": _STRING}),
            "open_stations": _array_of(
                {"name": _STRING, "path": _STRING, "reached_when": _NULLABLE_STRING}
            ),
        }
    ),
    READ_CHANGE_STEP: _required_object(
        {
            "project": _STRING,
            "instance_root": _STRING,
            "state_file": _STRING,
            "status": {
                **_STRING,
                "enum": [
                    "running",
                    "no-state-file",
                    "unreadable",
                    "not-a-change-walk",
                    "ended",
                    "nothing-pending",
                ],
            },
            "change": _NULLABLE_STRING,
            "steps": _array_of({"step": _STRING, "run": _STRING}),
        }
    ),
    READ_WALK_STATES: _required_object(
        {
            "project": _STRING,
            "instance_root": _STRING,
            "walks": {
                "type": "array",
                "items": _closed_object(
                    {
                        "kind": {
                            **_STRING,
                            "enum": ["walk", "change", "build-idea", "product-docs"],
                        },
                        "state_file": _STRING,
                        "case": {
                            **_STRING,
                            "enum": [
                                "no-state-file",
                                "unreadable",
                                "not-a-walk-of-its-kind",
                                "ended",
                                "running",
                            ],
                        },
                        "end": {"description": "The end as the file records it, or null."},
                        "reason": _NULLABLE_STRING,
                        "steps": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "step": _STRING,
                                    "run": _STRING,
                                    "row": _STRING,
                                    "move": _NULLABLE_STRING,
                                    "document": _STRING,
                                },
                                "additionalProperties": False,
                            },
                        },
                    }
                ),
            },
            "latest_report": _closed_object(
                {
                    "path": _STRING,
                    "kind": {**_STRING, "enum": ["shukuba-refine", "nemawashi-refine"]},
                    "written_at": _NULLABLE_STRING,
                    "readable": {"type": "boolean"},
                },
                nullable=True,
            ),
            "next_moves": {
                "type": "array",
                "items": _closed_object(
                    {
                        "number": _NULLABLE_STRING,
                        "move": _NULLABLE_STRING,
                        "whose": _NULLABLE_STRING,
                        "command": _NULLABLE_STRING,
                        "after": _NULLABLE_STRING,
                        "from": _NULLABLE_STRING,
                    }
                ),
            },
        }
    ),
}

# A tool the scenario lists beyond the three readings: a move tool or a launcher tool.
OTHER_OUTPUT_SCHEMA = {"type": "object", "properties": {}, "required": []}

NO_JOURNEY_FOLDER = (
    "No journey folder for project '{project}' under '{instance_root}'. "
    "A project's journey is read from system/projects/{project}/journey/ in that root. "
    "Check the name against the folders in system/projects/."
)

POLL_SECONDS = 0.05


class Server:
    def __init__(self, control: Path) -> None:
        self.control = control
        self.write_lock = threading.Lock()

    # --- the control folder

    def _read_json(self, name: str, default: object) -> object:
        try:
            return json.loads((self.control / name).read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return default

    def _append(self, name: str, entry: dict) -> None:
        with self.write_lock:
            with (self.control / name).open("a", encoding="utf-8") as record:
                record.write(json.dumps(entry) + "\n")

    def down(self) -> bool:
        return (self.control / "down").exists()

    def hanging(self) -> bool:
        return (self.control / "hang").exists()

    def tools(self) -> list[str]:
        listed = self._read_json("tools.json", list(READINGS))
        return [name for name in listed if isinstance(name, str)]

    def answer_for(self, project: str, tool: str) -> dict | None:
        answers = self._read_json("answers.json", {})
        if not isinstance(answers, dict):
            return None
        by_tool = answers.get(project)
        if not isinstance(by_tool, dict):
            return None
        answer = by_tool.get(tool)
        return answer if isinstance(answer, dict) else None

    # --- the transport

    def send(self, line: str) -> None:
        with self.write_lock:
            sys.stdout.write(line + "\n")
            sys.stdout.flush()

    def reply(self, request_id: object, result: dict) -> None:
        self.send(json.dumps({"jsonrpc": "2.0", "id": request_id, "result": result}))

    def error(self, request_id: object, code: int, message: str) -> None:
        self.send(
            json.dumps(
                {"jsonrpc": "2.0", "id": request_id, "error": {"code": code, "message": message}}
            )
        )

    def serve(self) -> None:
        answering: list[threading.Thread] = []
        try:
            self._serve(answering)
        finally:
            # The input has closed: send what is still being answered, then end.
            for thread in answering:
                thread.join(timeout=5)

    def _serve(self, answering: list[threading.Thread]) -> None:
        for raw in sys.stdin:
            line = raw.strip()
            if not line:
                continue
            if self.down():
                os._exit(0)
            try:
                message = json.loads(line)
            except ValueError:
                self.error(None, -32700, "The line is not JSON.")
                continue
            if not isinstance(message, dict):
                self.error(None, -32600, "The message is not a request.")
                continue
            self._append("calls.jsonl", {"method": message.get("method"), "params": message.get("params")})
            if "id" not in message:
                continue
            thread = threading.Thread(target=self.answer, args=(message,), daemon=True)
            thread.start()
            answering.append(thread)

    def answer(self, message: dict) -> None:
        while self.hanging():
            time.sleep(POLL_SECONDS)
        request_id = message.get("id")
        method = message.get("method")
        params = message.get("params") or {}
        if method == "initialize":
            requested = params.get("protocolVersion")
            self.reply(
                request_id,
                {
                    "protocolVersion": requested
                    if requested in PROTOCOL_VERSIONS
                    else PROTOCOL_VERSIONS[-1],
                    "capabilities": {"tools": {"listChanged": False}},
                    "serverInfo": {"name": "kensaiapp", "version": "scripted"},
                },
            )
            return
        if method == "ping":
            self.reply(request_id, {})
            return
        if method == "tools/list":
            self.reply(request_id, {"tools": [self._listing(name) for name in self.tools()]})
            return
        if method == "tools/call":
            self._call(request_id, params)
            return
        self.error(request_id, -32601, f"Unknown method: {method}")

    def _listing(self, name: str) -> dict:
        return {
            "name": name,
            "description": f"The scripted {name}.",
            "inputSchema": INPUT_SCHEMA,
            "outputSchema": OUTPUT_SCHEMAS.get(name, OTHER_OUTPUT_SCHEMA),
        }

    def _call(self, request_id: object, params: dict) -> None:
        name = params.get("name")
        arguments = params.get("arguments") or {}
        if name not in self.tools():
            self.error(request_id, -32602, f"Unknown tool: {name}")
            return
        if name not in READINGS:
            # A move or launcher tool: the scenario only lists it, and records any call to it.
            self.reply(request_id, {"content": [], "structuredContent": {}, "isError": False})
            return
        project = str(arguments.get("project", ""))
        instance_root = str(arguments.get("instance_root", ""))
        answer = self.answer_for(project, name) or _default_answer(name)
        delay = answer.get("delay")
        if isinstance(delay, (int, float)) and delay > 0:
            time.sleep(delay)
        answer = _filled(answer, instance_root=instance_root, project=project)
        if "raw" in answer:
            self.send(str(answer["raw"]))
            return
        if "refusal" in answer:
            text = str(answer["refusal"])
            self.reply(request_id, {"content": [{"type": "text", "text": text}], "isError": True})
            return
        data = answer.get("data", {})
        self.reply(
            request_id,
            {
                "content": [{"type": "text", "text": json.dumps(data)}],
                "structuredContent": data,
                "isError": False,
            },
        )


def _default_answer(tool: str) -> dict:
    if tool == READ_JOURNEY:
        return {"refusal": NO_JOURNEY_FOLDER}
    if tool == READ_CHANGE_STEP:
        return {"data": change_step_answer()}
    return {"data": walk_states_answer()}


def change_step_answer(
    status: str = "no-state-file", change: str | None = None, steps: list[dict] | None = None
) -> dict:
    return {
        "project": "{project}",
        "instance_root": "{instance_root}",
        "state_file": "{instance_root}/system/logs/chain-{project}-state.json",
        "status": status,
        "change": change,
        "steps": steps or [],
    }


WALK_STATE_FILES = {
    "walk": "chain-walk-{project}-state.json",
    "change": "chain-{project}-change-state.json",
    "build-idea": "build-idea-{project}-state.json",
    "product-docs": "chain-{project}-state.json",
}


def walk_states_answer(running: dict[str, list[dict]] | None = None) -> dict:
    running = running or {}
    walks = []
    for kind, file_name in WALK_STATE_FILES.items():
        is_running = kind in running
        walks.append(
            {
                "kind": kind,
                "state_file": "{instance_root}/system/logs/" + file_name,
                "case": "running" if is_running else "no-state-file",
                "end": None,
                "reason": None,
                "steps": running.get(kind, []),
            }
        )
    return {
        "project": "{project}",
        "instance_root": "{instance_root}",
        "walks": walks,
        "latest_report": None,
        "next_moves": [],
    }


def _filled(value: object, *, instance_root: str, project: str) -> object:
    if isinstance(value, str):
        return value.replace("{instance_root}", instance_root).replace("{project}", project)
    if isinstance(value, list):
        return [_filled(item, instance_root=instance_root, project=project) for item in value]
    if isinstance(value, dict):
        return {
            key: _filled(item, instance_root=instance_root, project=project)
            for key, item in value.items()
        }
    return value


def main() -> int:
    control = Path(sys.argv[1])
    given = sys.argv[2:]
    server = Server(control)
    server._append(
        "starts.jsonl",
        {
            "arguments": given,
            "role_given": any(argument == "--role" or argument.startswith("--role=") for argument in given),
            "seat_given": "KENSAIAPP_SEAT" in os.environ,
            "path": os.environ.get("PATH"),
        },
    )
    if server.down():
        return 1
    server.serve()
    return 0


if __name__ == "__main__":
    sys.exit(main())
