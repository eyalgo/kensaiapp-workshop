import { expect, test, vi } from "vitest";
import { HeldQuestions } from "../../src/server/held-questions";

const FRUIT = { question: "Which fruit?", options: [{ label: "Fig" }, { label: "Plum" }] };
const SIDES = { ...FRUIT, question: "Which sides?", multiSelect: true };
const callOf = (...questions: readonly object[]) => ({
  session_id: "s1",
  tool_name: "AskUserQuestion",
  tool_input: { questions },
});
const shown = (...texts: readonly string[]) =>
  texts.map((text) => ({ text, options: [], takesSeveral: false }));
function holding(...questions: readonly object[]) {
  const held = new HeldQuestions();
  const finish = vi.fn();
  const hangUp = held.hold(callOf(...questions), finish);
  const texts = questions.map((one) => (one as typeof FRUIT).question);
  const id = held.replyFor("s1", shown(...texts))?.id;
  return { held, finish, hangUp, id };
}

test("the picks go back with the question as it was asked, and only once", () => {
  const { held, finish, id } = holding(FRUIT, SIDES);
  expect(held.answer(id, [["Plum"], ["Fig", "my own"]])).toBe(true);
  expect(finish).toHaveBeenCalledExactlyOnceWith({
    behavior: "allow",
    updatedInput: {
      questions: [FRUIT, SIDES],
      answers: { "Which fruit?": "Plum", "Which sides?": "Fig, my own" },
    },
  });
  expect(held.replyFor("s1", shown("Which fruit?", "Which sides?"))).toEqual({ id, isSent: true });
  expect(held.answer(id, [["Fig"], ["Fig"]])).toBe(false);
});

test("picks that do not fit the question are refused, and it stays open", () => {
  const { held, finish, id } = holding(FRUIT);
  for (const picks of [undefined, [], [[]], [[" "]], [["Fig", "Plum"]], [["Fig"], ["Fig"]], [[7]]])
    expect(held.answer(id, picks)).toBe(false);
  expect(held.answer("another", [["Fig"]])).toBe(false);
  expect(finish).not.toHaveBeenCalled();
  expect(held.answer(id, [["Fig"]])).toBe(true);
});

test("a question answered in the terminal is let go, and a late click does nothing", () => {
  const { held, finish, id } = holding(FRUIT);
  expect(held.replyFor("s1", undefined)).toBeNull();
  expect(finish).toHaveBeenCalledExactlyOnceWith();
  expect(held.answer(id, [["Fig"]])).toBe(false);
});

test("a question waits for the conversation to show it, which can come after the call", () => {
  const held = new HeldQuestions();
  const finish = vi.fn();
  held.hold(callOf(FRUIT), finish);
  expect(held.replyFor("s1", undefined)).toBeNull();
  expect(held.replyFor("s1", shown("Which fruit?"))).toMatchObject({ isSent: false });
  expect(finish).not.toHaveBeenCalled();
});

test("a session's next question takes the place of its last, and a hang-up closes only its own", () => {
  const { held, finish, hangUp } = holding(FRUIT);
  held.hold(callOf(SIDES), vi.fn());
  expect(finish).toHaveBeenCalledExactlyOnceWith();
  hangUp?.();
  expect(held.replyFor("s1", shown("Which sides?"))).toMatchObject({ isSent: false });
});

test("a session that ends closes its question", () => {
  const { held, hangUp } = holding(FRUIT);
  hangUp?.();
  expect(held.replyFor("s1", shown("Which fruit?"))).toBeNull();
});

test("a call that is not a question is not held", () => {
  const held = new HeldQuestions();
  expect(held.hold({ ...callOf(FRUIT), tool_name: "Bash" }, vi.fn())).toBeUndefined();
  expect(held.hold(callOf(), vi.fn())).toBeUndefined();
});
