import type { Entry } from "../fleet";
import { createAnswerForm } from "./answer-form";
import { make } from "./element";
import { drawWords } from "./words";

type Step = Extract<Entry, { kind: "step" }>;
type Asked = Extract<Entry, { kind: "question" }>;

/** What is drawn as one piece: a run of steps with nothing said between them, or one other entry. */
export type Piece =
  | { readonly kind: "steps"; readonly steps: readonly Step[] }
  | { readonly kind: "entry"; readonly entry: Exclude<Entry, Step> };

export function piecesOf(entries: readonly Entry[]): readonly Piece[] {
  const pieces: Piece[] = [];
  for (const entry of entries) {
    const last = pieces.at(-1);
    if (entry.kind !== "step") pieces.push({ kind: "entry", entry });
    else if (last?.kind === "steps")
      pieces.splice(-1, 1, { kind: "steps", steps: [...last.steps, entry] });
    else pieces.push({ kind: "steps", steps: [entry] });
  }
  return pieces;
}

export function pieceKey(piece: Piece): string {
  return piece.kind === "steps" ? (piece.steps[0]?.id ?? "") : piece.entry.id;
}

function timeWords(at: string): string {
  const time = new Date(at);
  if (Number.isNaN(time.getTime())) return "";
  const clock = time.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  const isToday = time.toDateString() === new Date().toDateString();
  return isToday
    ? clock
    : `${time.toLocaleDateString([], { day: "numeric", month: "short" })} ${clock}`;
}

const stepWords = ({ label, detail }: Step) => (detail ? `${label}: ${detail}` : label);

function drawSteps(steps: readonly Step[]): HTMLElement {
  const last = steps.at(-1);
  const latest = last ? stepWords(last) : "";
  if (steps.length === 1) return make("p", "entry steps", latest);
  const list = make("ol", "", ...steps.map((step) => make("li", "", stepWords(step))));
  return make(
    "details",
    "entry steps",
    make("summary", "", `${steps.length} steps, last · ${latest}`),
    list,
  );
}

function drawQuestions({ questions, reply, isAnswered }: Asked): readonly HTMLElement[] {
  if (reply && !reply.isSent && !isAnswered) return [createAnswerForm(reply.id, questions)];
  return questions.map(({ text, options }) => {
    const choices = make("ul", "", ...options.map(({ label }) => make("li", "", label)));
    return make("div", "words", make("p", "", text), choices);
  });
}

function fromWords(entry: Exclude<Entry, Step>): string {
  if (entry.kind === "owner") return "You";
  if (entry.kind === "said") return "";
  if (entry.isAnswered) return "Asked you, answered";
  if (entry.reply === null) return "Asking you. Answer in its terminal";
  return entry.reply.isSent
    ? "Asked you, answer sent"
    : "Asking you. Answer here or in its terminal";
}

export function drawPiece(piece: Piece): HTMLElement {
  if (piece.kind === "steps") return drawSteps(piece.steps);
  const { entry } = piece;
  const from = [fromWords(entry), timeWords(entry.at)].filter(Boolean).join(" · ");
  const body = entry.kind === "question" ? drawQuestions(entry) : [drawWords(entry.text)];
  const drawn = make("article", "entry", make("p", "entry-from", from), ...body);
  drawn.dataset["kind"] = entry.kind;
  if (entry.kind === "question")
    drawn.dataset["open"] = String(!entry.isAnswered && !entry.reply?.isSent);
  return drawn;
}
