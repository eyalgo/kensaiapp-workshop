// A scripted stand-in for KensaiApp's journey server, for the test build's end-to-end runs.
//
// It speaks MCP over standard input and output, one JSON line a message. It lists the reading
// tools it is told to offer, of the three, and answers each `tools/call` from `control.json` in
// the control folder it is given as its first argument, read afresh at each message, so a test changes what it says at a
// known moment. It records each start in `starts.log` and each call in `calls.log`, one JSON line
// each, in the same folder.
//
// The control file holds:
//   tools     the names `tools/list` gives
//   answers   the `structuredContent` each tool gives, by tool name; the server fills in the
//             `project` and `instance_root` the call named
//   refusals  project name -> the text it refuses that project with (an `isError` result)
//   exit      true: the process ends at the next message, answering nothing
//   down      true: a process that starts ends at once

import { appendFileSync, readFileSync } from "node:fs";
import { createInterface } from "node:readline";
import { join } from "node:path";

const folder = process.argv[2];
const control = () => JSON.parse(readFileSync(join(folder, "control.json"), "utf8"));
const note = (file, record) => appendFileSync(join(folder, file), `${JSON.stringify(record)}\n`);
const send = (message) =>
  process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);

note("starts.log", { pid: process.pid, at: Date.now() });
if (control().down === true) process.exit(1);

function call(id, params) {
  const { name, arguments: given = {} } = params;
  note("calls.log", { tool: name, arguments: given, at: Date.now() });
  const now = control();
  const refusal = now.refusals?.[given.project];
  if (refusal !== undefined) {
    send({ id, result: { content: [{ type: "text", text: refusal }], isError: true } });
    return;
  }
  const answer = {
    ...now.answers?.[name],
    project: given.project,
    instance_root: given.instance_root,
  };
  send({
    id,
    result: {
      content: [{ type: "text", text: JSON.stringify(answer) }],
      structuredContent: answer,
      isError: false,
    },
  });
}

createInterface({ input: process.stdin }).on("line", (line) => {
  let request;
  try {
    request = JSON.parse(line);
  } catch {
    return;
  }
  if (control().exit === true) process.exit(0);
  switch (request.method) {
    case "initialize":
      send({
        id: request.id,
        result: {
          protocolVersion: "2025-06-18",
          capabilities: { tools: {} },
          serverInfo: { name: "scripted-journey-server", version: "0" },
        },
      });
      break;
    case "tools/list":
      send({ id: request.id, result: { tools: control().tools.map((name) => ({ name })) } });
      break;
    case "tools/call":
      call(request.id, request.params ?? {});
      break;
    default:
  }
});
