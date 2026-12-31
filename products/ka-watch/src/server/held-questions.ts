import { randomUUID } from "node:crypto";
import type { Question, Reply } from "../fleet.ts";
import { isObject, type JsonObject, listOf, textOf } from "./json.ts";

const MOST_CHARACTERS = 10_000;

type Held = {
  readonly id: string;
  readonly input: JsonObject;
  readonly questions: readonly JsonObject[];
  /** Ends the session's call: with its answer, or with nothing, which leaves it to the terminal. */
  readonly finish: (decision?: JsonObject) => void;
  /** True once the question was found in the conversation, which is written after the call comes. */
  isSeen: boolean;
  isSent: boolean;
};

const wordsOf = (questions: readonly JsonObject[]) =>
  JSON.stringify(questions.map((question) => textOf(question["question"])));

/** One question's answer in the words Claude Code expects, or undefined where it does not fit. */
function answerTo(question: JsonObject, picked: unknown): string | undefined {
  const words = listOf(picked).map((one) => textOf(one)?.trim() ?? "");
  const isFit =
    words.length > 0 &&
    (words.length === 1 || question["multiSelect"] === true) &&
    words.every((one) => one !== "" && one.length <= MOST_CHARACTERS);
  return isFit ? words.join(", ") : undefined;
}

/**
 * The questions sessions wait on, each a call from Claude Code's `PermissionRequest` hook that is
 * kept open until the owner answers on the page. The terminal shows the same question meanwhile, and
 * Claude Code does not say when it was answered there: `replyFor` learns that from the conversation.
 */
export class HeldQuestions {
  /** By session id. A session asks one question at a time, so a newer one replaces the older. */
  readonly #held = new Map<string, Held>();

  /** Holds the hook's call. Returns what to run when the caller hangs up, or undefined if it is no question. */
  hold(call: JsonObject, finish: Held["finish"]): (() => void) | undefined {
    const sessionId = textOf(call["session_id"]);
    const input = call["tool_input"];
    if (sessionId === undefined || !isObject(input) || call["tool_name"] !== "AskUserQuestion")
      return undefined;
    const questions = listOf(input["questions"]).filter(isObject);
    if (questions.length === 0) return undefined;
    this.#release(sessionId);
    const held: Held = {
      id: randomUUID(),
      input,
      questions,
      finish,
      isSeen: false,
      isSent: false,
    };
    this.#held.set(sessionId, held);
    return () => {
      if (this.#held.get(sessionId) === held && !held.isSent) this.#held.delete(sessionId);
    };
  }

  /** How the page may answer what a session's conversation has open. `open` is undefined for nothing. */
  replyFor(sessionId: string, open: readonly Question[] | undefined): Reply | null {
    const held = this.#held.get(sessionId);
    if (held === undefined) return null;
    const isThis =
      open !== undefined &&
      JSON.stringify(open.map(({ text }) => text)) === wordsOf(held.questions);
    if (isThis) {
      held.isSeen = true;
      return { id: held.id, isSent: held.isSent };
    }
    if (held.isSeen) this.#release(sessionId);
    return null;
  }

  /** Answers a held question, one list of picks for each of its questions. False if it took nothing. */
  answer(id: unknown, picks: unknown): boolean {
    const held = [...this.#held.values()].find((one) => one.id === id);
    const picked = listOf(picks);
    if (held === undefined || held.isSent || picked.length !== held.questions.length) return false;
    const answers: [string, string][] = [];
    for (const [index, question] of held.questions.entries()) {
      const answer = answerTo(question, picked[index]);
      if (answer === undefined) return false;
      answers.push([textOf(question["question"]) ?? "", answer]);
    }
    held.isSent = true;
    held.finish({
      behavior: "allow",
      updatedInput: { ...held.input, answers: Object.fromEntries(answers) },
    });
    return true;
  }

  #release(sessionId: string): void {
    const held = this.#held.get(sessionId);
    this.#held.delete(sessionId);
    if (held && !held.isSent) held.finish();
  }
}
