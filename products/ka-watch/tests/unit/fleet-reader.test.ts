import { expect, test } from "vitest";
import { findCore } from "../../src/server/core-path";
import { conversationPath, FleetReader } from "../../src/server/fleet-reader";
import { HeldQuestions } from "../../src/server/held-questions";
import { satellitesIn } from "../../src/server/roster";
import { fakeMachine } from "./fake-machine";

const HOME = "/home/owner";
const SATELLITES = [
  "## The two kinds",
  "| `not-an-instance` | `/nowhere` |",
  "## Consumer satellites",
  "| satellite | path |",
  "| `shop` | `~/shop` |",
].join("\n");
const duty = (pid: number, name: string, projects: readonly string[] = []) =>
  JSON.stringify({
    name,
    pid,
    started_at: "2026-01-02T03:00:00+00:00",
    projects,
    keeps_queue: true,
  });
const live = (more: object = {}) =>
  JSON.stringify({
    procStart: "Fri Jan  2 03:00:00 2026",
    cwd: "/home/owner/shop.app",
    sessionId: "s1",
    status: "shell",
    statusUpdatedAt: 5,
    ...more,
  });
const CONVERSATION = conversationPath(`${HOME}/.claude`, "/home/owner/shop.app", "s1");
const SAID = JSON.stringify({
  type: "assistant",
  uuid: "a",
  timestamp: "",
  message: { content: [{ type: "text", text: "**All** `green`." }] },
});
const files = {
  "/dev/system/satellites.md": SATELLITES,
  [`${HOME}/shop/system/logs/on-call/7.json`]: duty(7, "shop-on-call", ["till"]),
  [`${HOME}/.claude/sessions/7.json`]: live(),
  [CONVERSATION]: SAID,
};
const readerOf = (
  onDisk: { readonly [path: string]: string },
  running: readonly number[],
  held = new HeldQuestions(),
) =>
  new FleetReader({ machine: fakeMachine(onDisk, running), core: "/dev/core", home: HOME, held });

test("an on-call session is shown with what it carries, its state and its latest words", async () => {
  const { sessions, output } = await readerOf(files, [7]).read(7);
  expect(sessions).toEqual([
    {
      pid: 7,
      name: "shop-on-call",
      instance: "shop",
      projects: ["till"],
      keepsQueue: true,
      state: "background",
      stateSince: 5,
      latest: "All green.",
    },
  ]);
  expect(output).toMatchObject({ pid: 7, hasEarlier: false, entries: [{ kind: "said" }] });
});

test("a session that has ended is not shown", async () => {
  expect((await readerOf(files, []).read(7)).sessions).toEqual([]);
});

test("a process that took over an ended session's id is not shown as that session", async () => {
  const recycled = {
    ...files,
    [`${HOME}/.claude/sessions/7.json`]: live({ procStart: "Fri Jan  2 09:00:00 2026" }),
  };
  expect((await readerOf(recycled, [7]).read(7)).sessions).toEqual([]);
});

test("a session with an unanswered question is waiting, whatever status it reports", async () => {
  const block = { type: "tool_use", id: "c", name: "AskUserQuestion", input: { questions: [] } };
  const asked = JSON.stringify({ type: "assistant", uuid: "q", message: { content: [block] } });
  const waiting = { ...files, [CONVERSATION]: `${SAID}\n${asked}` };
  expect((await readerOf(waiting, [7]).read(undefined)).sessions[0]?.state).toBe("waiting");
});

test("a question the hook holds can be answered on the page, and one it does not hold cannot", async () => {
  const input = { questions: [{ question: "Ship it?", options: [{ label: "Yes" }] }] };
  const block = { type: "tool_use", id: "c", name: "AskUserQuestion", input };
  const asked = JSON.stringify({ type: "assistant", uuid: "q", message: { content: [block] } });
  const waiting = { ...files, [CONVERSATION]: `${SAID}\n${asked}` };
  const held = new HeldQuestions();
  const reader = readerOf(waiting, [7], held);
  const last = async () => (await reader.read(7)).output?.entries.at(-1);
  expect(await last()).toMatchObject({ reply: null });
  held.hold({ session_id: "s1", tool_name: "AskUserQuestion", tool_input: input }, () => {});
  expect(await last()).toMatchObject({ reply: { isSent: false } });
});

test("a session with no saved conversation is still listed", async () => {
  const { [CONVERSATION]: _gone, ...silent } = files;
  const { sessions, output } = await readerOf(silent, [7]).read(7);
  expect(sessions[0]).toMatchObject({ name: "shop-on-call", latest: null });
  expect(output?.entries).toEqual([]);
});

test("only the tables of instances are read as instances", () => {
  expect(satellitesIn(SATELLITES, HOME)).toEqual([{ name: "shop", root: `${HOME}/shop` }]);
});

test("the core is the setting's, else the nearest .env's above", async () => {
  const machine = fakeMachine({ "/a/.env": "TOKEN=x\nCORE=/dev/core\n" });
  expect(await findCore(machine, {}, "/a/b/c")).toBe("/dev/core");
  expect(await findCore(machine, { KA_WATCH_CORE: "/other" }, "/a/b/c")).toBe("/other");
  expect(await findCore(machine, {}, "/z")).toBeUndefined();
});
