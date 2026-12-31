import type { Output, Session } from "../fleet";
import { make } from "./element";
import { drawPiece, pieceKey, piecesOf } from "./entries";
import { stateChip } from "./state-words";

/** How near the end still counts as reading the end, so that new output is followed. */
const END_REACH_PX = 60;

export type OutputPanel = {
  readonly element: HTMLElement;
  readonly update: (session: Session | undefined, output: Output | null) => void;
};

/**
 * The open session's output, newest last. A piece that did not change keeps its element, so a
 * selection, an opened list of steps and the reader's place all outlive an update.
 */
export function createOutputPanel(): OutputPanel {
  const head = make("header", "output-head");
  const entries = make("div", "entries");
  entries.tabIndex = 0;
  entries.setAttribute("role", "log");
  entries.setAttribute("aria-live", "off");
  entries.setAttribute("aria-label", "Output");
  const element = make("section", "output", head, entries);
  let drawn = new Map<string, { content: string; element: HTMLElement }>();
  let shownPid: number | undefined;

  const drawEntries = (output: Output) => {
    const next: typeof drawn = new Map();
    for (const piece of piecesOf(output.entries)) {
      const key = pieceKey(piece);
      const content = JSON.stringify(piece);
      const before = drawn.get(key);
      const isKept = before?.content === content;
      const made = isKept ? before.element : drawPiece(piece);
      if (!isKept && before?.element instanceof HTMLDetailsElement) {
        made.toggleAttribute("open", before.element.open);
      }
      next.set(key, { content, element: made });
    }
    drawn = next;
    const wanted: HTMLElement[] = [...next.values()].map((one) => one.element);
    if (output.hasEarlier) wanted.unshift(make("p", "empty", "Earlier output is in the terminal."));
    if (wanted.length === 0) wanted.push(make("p", "empty", "This session has said nothing yet."));
    const isSame =
      wanted.length === entries.children.length &&
      wanted.every((one, index) => one === entries.children[index] || one.className === "empty");
    if (!isSame) entries.replaceChildren(...wanted);
  };

  return {
    element,
    update: (session, output) => {
      element.hidden = session === undefined || output === null;
      if (session === undefined || output === null) return;
      head.replaceChildren(make("h2", "output-name", session.name), stateChip(session, Date.now()));
      const isNew = shownPid !== output.pid;
      const { scrollTop, scrollHeight, clientHeight } = entries;
      const isAtEnd = scrollHeight - scrollTop - clientHeight < END_REACH_PX;
      shownPid = output.pid;
      drawEntries(output);
      entries.scrollTop = isNew || isAtEnd ? entries.scrollHeight : scrollTop;
    },
  };
}
