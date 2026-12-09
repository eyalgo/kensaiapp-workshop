import type { Removal } from "../bridge";
import { logger } from "../logger";
import { makeElement } from "./element";
import type { Surface } from "./shared-controls";

/** One instance's "Remove from the list" with its confirmation in place. */
export type RemovalControl = {
  element: HTMLElement;
  /** Takes the words of a newer view; an open confirmation stays open. */
  update: (removal: Removal) => void;
};

/**
 * The confirmation is this element's own open state, so a renderer that keeps the element for an
 * instance id keeps the confirmation open across new views of the same screen. It opens with focus
 * on the choice that keeps the instance; Escape and keep close it without a call.
 */
export function createRemoval(surface: Surface, id: string, removal: Removal): RemovalControl {
  const doc = surface.announcer.element.ownerDocument;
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

  let announcement = removal.removed_announcement;

  const close = (): void => {
    confirmation.hidden = true;
    opener.setAttribute("aria-expanded", "false");
  };
  const open = (): void => {
    confirmation.hidden = false;
    opener.setAttribute("aria-expanded", "true");
    keep.focus();
  };

  opener.addEventListener("click", open);
  keep.addEventListener("click", () => {
    close();
    opener.focus();
  });
  confirmation.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    event.preventDefault();
    close();
    opener.focus();
  });
  remove.addEventListener("click", () => {
    close();
    surface.bridge.removeInstance(id).then(
      (reply) => {
        if ("outcome" in reply && reply.outcome === "done")
          surface.announcer.announce(announcement);
      },
      (error: unknown) => {
        logger.error("removing an instance failed", {
          reason: error instanceof Error ? error.message : String(error),
        });
      },
    );
  });

  const update = (next: Removal): void => {
    opener.textContent = next.label;
    if (next.label_name === undefined) opener.removeAttribute("aria-label");
    else opener.setAttribute("aria-label", next.label_name);
    sentence.textContent = next.confirmation;
    keep.textContent = next.keep;
    remove.textContent = next.remove;
    announcement = next.removed_announcement;
  };
  update(removal);
  close();
  return { element: root, update };
}
