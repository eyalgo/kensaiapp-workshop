import { expect, test } from "vitest";
import { entriesIn } from "../../src/server/transcript";

const AT = "2026-01-02T03:04:05.000Z";
const lines = (...records: readonly object[]) =>
  records.map((record) => JSON.stringify(record)).join("\n");
const said = (uuid: string, ...content: readonly object[]) => ({
  type: "assistant",
  uuid,
  timestamp: AT,
  message: { content },
});
const prompted = (uuid: string, content: unknown, kind?: string) => ({
  type: "user",
  uuid,
  timestamp: AT,
  message: { content },
  ...(kind === undefined ? {} : { origin: { kind } }),
});
const asking = said("a", {
  type: "tool_use",
  id: "call",
  name: "AskUserQuestion",
  input: { questions: [{ question: "Ship it?", options: [{ label: "Yes" }, { label: "No" }] }] },
});

test("the session's words and the owner's are entries, and its thinking is not", () => {
  const text = lines(
    prompted("p", "walk it", "human"),
    said("a", { type: "thinking", thinking: "hm" }, { type: "text", text: "Walking." }),
  );
  expect(entriesIn(text)).toEqual([
    { kind: "owner", id: "p", at: AT, text: "walk it" },
    { kind: "said", id: "a:1", at: AT, text: "Walking." },
  ]);
});

test("what the harness put to the session is never shown as the owner's words", () => {
  const text = lines(
    prompted("n", "<task-notification>", "task-notification"),
    prompted("c", "<command-name>/clear</command-name>"),
    prompted("m", "Another session says", "peer"),
  );
  expect(entriesIn(text)).toEqual([
    { kind: "step", id: "m", at: AT, label: "Message from another session", detail: "" },
  ]);
});

test("a prompt sent while the session was busy is the owner's", () => {
  const attachment = { type: "queued_command", prompt: "and then stop", origin: { kind: "human" } };
  const text = lines({ type: "attachment", uuid: "q", timestamp: AT, attachment });
  expect(entriesIn(text)).toEqual([{ kind: "owner", id: "q", at: AT, text: "and then stop" }]);
});

test("a step is told by its description, and an MCP tool by its server and name", () => {
  const text = lines(
    said("a", {
      type: "tool_use",
      id: "1",
      name: "Bash",
      input: { command: "ls", description: "List files" },
    }),
    said("b", { type: "tool_use", id: "2", name: "mcp__desk__read_walk", input: {} }),
  );
  expect(entriesIn(text)).toMatchObject([
    { label: "Bash", detail: "List files" },
    { label: "desk · read_walk", detail: "" },
  ]);
});

test("a question is open until its answer is recorded", () => {
  const question = {
    questions: [{ text: "Ship it?", options: [{ label: "Yes" }, { label: "No" }] }],
  };
  expect(entriesIn(lines(asking))).toMatchObject([{ ...question, isAnswered: false }]);
  const answer = prompted("r", [{ type: "tool_result", tool_use_id: "call", content: "Yes" }]);
  expect(entriesIn(lines(asking, answer))).toMatchObject([{ ...question, isAnswered: true }]);
});

test("a subagent's records and a line caught mid-write are passed over", () => {
  const side = { ...said("s", { type: "text", text: "aside" }), isSidechain: true };
  expect(entriesIn(`${lines(side)}\n{"type":"assis`)).toEqual([]);
});
