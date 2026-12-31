import type { Session } from "../fleet";
import { make } from "./element";
import { stateChip } from "./state-words";

function carriesWords({ instance, projects, keepsQueue }: Session): string {
  const carries = [...projects, ...(keepsQueue ? ["the queue"] : [])];
  return `${instance} · ${carries.join(", ") || "carries nothing yet"}`;
}

export type SessionList = {
  readonly element: HTMLElement;
  readonly update: (sessions: readonly Session[], openPid: number | undefined) => void;
};

/** The on-call sessions, one button each. Each button outlives an update, so focus stays on it. */
export function createSessionList(open: (pid: number) => void): SessionList {
  const element = make("ul", "sessions");
  element.setAttribute("aria-label", "On-call sessions");
  const kept = new Map<number, { item: HTMLLIElement; button: HTMLButtonElement }>();

  const itemOf = (pid: number) => {
    const found = kept.get(pid);
    if (found) return found;
    const button = make("button", "session");
    button.type = "button";
    button.addEventListener("click", () => open(pid));
    const made = { item: make("li", "", button), button };
    kept.set(pid, made);
    return made;
  };

  return {
    element,
    update: (sessions, openPid) => {
      const now = Date.now();
      const pids = new Set(sessions.map(({ pid }) => pid));
      for (const [pid, { item }] of kept) {
        if (pids.has(pid)) continue;
        item.remove();
        kept.delete(pid);
      }
      for (const [index, session] of sessions.entries()) {
        const { item, button } = itemOf(session.pid);
        const name = make("span", "session-name", session.name);
        button.replaceChildren(
          make("span", "session-head", name, stateChip(session, now)),
          make("span", "session-carries", carriesWords(session)),
          make("span", "session-latest", session.latest ?? "Nothing said yet."),
        );
        button.setAttribute("aria-current", String(session.pid === openPid));
        if (element.children[index] !== item)
          element.insertBefore(item, element.children[index] ?? null);
      }
    },
  };
}
