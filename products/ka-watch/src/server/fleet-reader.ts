import { join } from "node:path";
import type { Entry, FleetReading, Session, SessionState } from "../fleet.ts";
import type { HeldQuestions } from "./held-questions.ts";
import { type JsonObject, parseObject, textOf } from "./json.ts";
import type { Machine } from "./machine.ts";
import { type Duty, readRoster } from "./roster.ts";
import { entriesIn } from "./transcript.ts";

const TAIL_BYTES = 4_000_000;
const MOST_ENTRIES = 300;
const LATEST_CHARACTERS = 220;

const STATES: { readonly [status: string]: SessionState } = {
  waiting: "waiting",
  busy: "working",
  shell: "background",
  idle: "idle",
};

type Asked = Extract<Entry, { kind: "question" }>;
type Conversation = { readonly entries: readonly Entry[]; readonly hasEarlier: boolean };
type Kept = { readonly fingerprint: string; readonly conversation: Conversation };
type Watched = { readonly session: Session; readonly conversation: Conversation };

const NO_CONVERSATION: Conversation = { entries: [], hasEarlier: false };

/** Claude Code files a conversation under its working folder's path, each other character a dash. */
export function conversationPath(claudeFolder: string, cwd: string, sessionId: string): string {
  return join(claudeFolder, "projects", cwd.replaceAll(/[^a-zA-Z0-9]/g, "-"), `${sessionId}.jsonl`);
}

/** A question is only open while nothing came after it: a session that moved on is not waiting. */
function openQuestion(entries: readonly Entry[]): Asked | undefined {
  const last = entries.at(-1);
  return last?.kind === "question" && !last.isAnswered ? last : undefined;
}

function latestOf(entries: readonly Entry[]): string | null {
  const last = entries.findLast((entry) => entry.kind === "said" || entry.kind === "question");
  if (last === undefined) return null;
  const text = last.kind === "question" ? (last.questions[0]?.text ?? "") : last.text;
  return text.replaceAll(/[`*#]/g, "").replaceAll(/\s+/g, " ").slice(0, LATEST_CHARACTERS);
}

export type FleetReaderSettings = {
  readonly machine: Machine;
  readonly core: string;
  readonly home: string;
  readonly held: HeldQuestions;
};

/** Reads the fleet: every on-call session still running, and the output of the one asked for. */
export class FleetReader {
  readonly #settings: FleetReaderSettings;
  readonly #claudeFolder: string;
  readonly #kept = new Map<string, Kept>();

  constructor(settings: FleetReaderSettings) {
    this.#settings = settings;
    this.#claudeFolder = join(settings.home, ".claude");
  }

  async read(openPid: number | undefined): Promise<FleetReading> {
    const { machine, core, home } = this.#settings;
    const duties = await readRoster(machine, core, home);
    const watched = (await Promise.all(duties.map((duty) => this.#watch(duty)))).flatMap(
      (one) => one ?? [],
    );
    const open = watched.find(({ session }) => session.pid === openPid);
    return {
      sessions: watched.map(({ session }) => session),
      output: open ? { pid: open.session.pid, ...open.conversation } : null,
    };
  }

  /** The session behind a record, or undefined once it has ended or its pid is another process's. */
  async #watch(duty: Duty): Promise<Watched | undefined> {
    const { machine } = this.#settings;
    if (!machine.isRunning(duty.pid)) return undefined;
    const text = await machine.readText(join(this.#claudeFolder, `sessions/${duty.pid}.json`));
    const live = text === undefined ? undefined : parseObject(text);
    // `procStart` is in UTC and does not say so.
    if (!live || Date.parse(`${textOf(live["procStart"])} UTC`) !== duty.startedAt)
      return undefined;
    const saved = await this.#conversationOf(live);
    const asked = openQuestion(saved.entries);
    const reply = this.#settings.held.replyFor(textOf(live["sessionId"]) ?? "", asked?.questions);
    const conversation =
      asked && reply
        ? { ...saved, entries: [...saved.entries.slice(0, -1), { ...asked, reply }] }
        : saved;
    const status = STATES[textOf(live["status"]) ?? ""] ?? "unknown";
    const since = live["statusUpdatedAt"];
    const session: Session = {
      pid: duty.pid,
      name: textOf(live["name"]) ?? duty.name,
      instance: duty.instance,
      projects: duty.projects,
      keepsQueue: duty.keepsQueue,
      state: asked ? "waiting" : status,
      stateSince: typeof since === "number" ? since : null,
      latest: latestOf(conversation.entries),
    };
    return { session, conversation };
  }

  async #conversationOf(live: JsonObject): Promise<Conversation> {
    const cwd = textOf(live["cwd"]);
    const sessionId = textOf(live["sessionId"]);
    if (cwd === undefined || sessionId === undefined) return NO_CONVERSATION;
    const { machine } = this.#settings;
    const path = conversationPath(this.#claudeFolder, cwd, sessionId);
    const fingerprint = await machine.fingerprint(path);
    if (fingerprint === undefined) return NO_CONVERSATION;
    const kept = this.#kept.get(path);
    if (kept?.fingerprint === fingerprint) return kept.conversation;
    const tail = await machine.readTail(path, TAIL_BYTES);
    if (tail === undefined) return NO_CONVERSATION;
    const entries = entriesIn(tail.text);
    const conversation = {
      entries: entries.slice(-MOST_ENTRIES),
      hasEarlier: !tail.isWhole || entries.length > MOST_ENTRIES,
    };
    this.#kept.set(path, { fingerprint, conversation });
    return conversation;
  }
}
