import type { Removal } from "../bridge";
import { makeElement } from "./element";
import { endedWith } from "./reply-outcome";
import { reportFailure, type Surface } from "./shared-controls";

/** One instance's "Remove from the list" with its confirmation in place. */
export type RemovalControl = {
  element: HTMLElement;
  /** Takes the words of a newer view; an open confirmation stays open. */
  update: (removal: Removal) => void;
};

/** The control's elements: the opener, and the confirmation with its sentence and two choices. */
type RemovalParts = {
  root: HTMLElement;
  opener: HTMLButtonElement;
  confirmation: HTMLElement;
  sentence: HTMLElement;
  keep: HTMLButtonElement;
  remove: HTMLButtonElement;
};

function buildParts(doc: Document): RemovalParts {
  const root = makeElement(doc, "div", "removal");
  const opener = makeElement(doc, "button", "removal-open");
  const confirmation = makeElement(doc, "div", "removal-confirmation");
  const sentence = makeElement(doc, "p", "removal-sentence");
  const keep = makeElement(doc, "button", "removal-keep");
  const remove = makeElement(doc, "button", "removal-remove");
  for (const button of [opener, keep, remove]) button.type = "button";
  confirmation.setAttribute("role", "group");
  confirmation.hidden = true;
  confirmation.append(sentence, keep, remove);
  root.append(opener, confirmation);
  return { root, opener, confirmation, sentence, keep, remove };
}

function setOpen(parts: RemovalParts, open: boolean): void {
  parts.confirmation.hidden = !open;
  parts.opener.setAttribute("aria-expanded", open ? "true" : "false");
  if (open) parts.keep.focus();
}

/** Keep and Escape close the confirmation without a call, and return focus to the opener. */
function wireOpenAndKeep(parts: RemovalParts): void {
  const keepInstance = (): void => {
    setOpen(parts, false);
    parts.opener.focus();
  };
  parts.opener.addEventListener("click", () => setOpen(parts, true));
  parts.keep.addEventListener("click", keepInstance);
  parts.confirmation.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    event.preventDefault();
    keepInstance();
  });
}

function showWords(parts: RemovalParts, removal: Removal): void {
  parts.opener.textContent = removal.label;
  if (removal.label_name === undefined) parts.opener.removeAttribute("aria-label");
  else parts.opener.setAttribute("aria-label", removal.label_name);
  parts.sentence.textContent = removal.confirmation;
  parts.keep.textContent = removal.keep;
  parts.remove.textContent = removal.remove;
}

/**
 * The confirmation is this element's own open state, so a renderer that keeps the element for an
 * instance id keeps the confirmation open across new views of the same screen. It opens with focus
 * on the choice that keeps the instance; Escape and keep close it without a call.
 */
export function createRemoval(surface: Surface, id: string, removal: Removal): RemovalControl {
  const parts = buildParts(surface.announcer.element.ownerDocument);
  let announcement = removal.removed_announcement;
  wireOpenAndKeep(parts);
  parts.remove.addEventListener("click", () => {
    setOpen(parts, false);
    surface.bridge.removeInstance(id).then(
      (reply) => {
        if (endedWith(reply, "done")) surface.announcer.announce(announcement);
      },
      (error: unknown) => reportFailure("removing an instance failed", error),
    );
  });
  const update = (next: Removal): void => {
    showWords(parts, next);
    announcement = next.removed_announcement;
  };
  update(removal);
  setOpen(parts, false);
  return { element: parts.root, update };
}
