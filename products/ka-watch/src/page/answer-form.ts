import type { Question } from "../fleet";
import { make } from "./element";

const UNSENT = "The answer was not sent. ka-watch has stopped answering.";

type Field = { readonly element: HTMLElement; readonly picks: () => readonly string[] };

/** Sends the picks, and gives the words for what went wrong, or an empty text. */
async function sendAnswer(id: string, picks: readonly (readonly string[])[]): Promise<string> {
  try {
    const response = await fetch("/api/answer", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ id, picks }),
    });
    if (response.ok) return "";
    return ((await response.json()) as { readonly error: string }).error;
  } catch {
    return UNSENT;
  }
}

/** One question's answers as buttons, and a line to type another. `picked` runs after each click. */
function createField(question: Question, picked: () => void): Field {
  const { text, options, takesSeveral } = question;
  const chosen = new Set<string>();
  const typed = make("input", "answer-typed");
  typed.type = "text";
  typed.placeholder = "Or type your own answer";
  typed.setAttribute("aria-label", `Your own answer to: ${text}`);

  const buttons = options.map(({ label, description }) => {
    const button = make("button", "answer", make("span", "answer-label", label));
    if (description) button.append(make("span", "answer-more", description));
    button.type = "button";
    button.setAttribute("aria-pressed", "false");
    button.addEventListener("click", () => {
      if (!takesSeveral) {
        chosen.clear();
        typed.value = "";
      }
      if (!chosen.delete(label)) chosen.add(label);
      showChosen();
      picked();
    });
    return { label, button };
  });
  const showChosen = () => {
    for (const { label, button } of buttons) {
      button.setAttribute("aria-pressed", String(chosen.has(label)));
    }
  };
  typed.addEventListener("input", () => {
    if (takesSeveral || typed.value === "") return;
    chosen.clear();
    showChosen();
  });

  const element = make(
    "div",
    "answer-field",
    make("p", "answer-question", text),
    ...buttons.map(({ button }) => button),
    typed,
  );
  element.setAttribute("role", "group");
  element.setAttribute("aria-label", text);
  const own = () => typed.value.trim();
  return {
    element,
    picks: () => [
      ...options.map(({ label }) => label).filter((label) => chosen.has(label)),
      ...(own() ? [own()] : []),
    ],
  };
}

/**
 * The answers to what a session asks. A click answers at once where there is one question with one
 * answer, as it does in the terminal; otherwise the owner picks first and then presses Send.
 */
export function createAnswerForm(id: string, questions: readonly Question[]): HTMLElement {
  const isOneClick = questions.length === 1 && !questions[0]?.takesSeveral;
  const problem = make("p", "answer-problem");
  problem.setAttribute("role", "alert");
  const submit = make("button", "action", "Send answer");
  submit.type = "submit";

  const send = async () => {
    const picks = fields.map((field) => field.picks());
    if (picks.some((one) => one.length === 0)) {
      problem.textContent = "Answer each question first.";
      return;
    }
    controls.disabled = true;
    problem.textContent = await sendAnswer(id, picks);
    // Once it is sent, the next read draws the question as answered, in this form's place.
    controls.disabled = problem.textContent === "";
  };
  const fields = questions.map((question) =>
    createField(question, () => {
      problem.textContent = "";
      if (isOneClick) void send();
    }),
  );
  const controls = make("fieldset", "", ...fields.map(({ element }) => element), submit);
  const form = make("form", "answers", controls, problem);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    void send();
  });
  return form;
}
