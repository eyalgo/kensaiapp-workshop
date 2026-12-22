import type { Mark } from "../bridge";
import { makeElement } from "./element";

/** One change mark on screen, in the words the view gives it. */
export type ChangeMark = {
  readonly element: HTMLElement;
  /**
   * Takes the mark of a newer view. True only when its key is new to this element: it showed no
   * mark, or another one. The caller takes the element off the page when there is no mark.
   */
  readonly update: (mark: Mark | undefined) => boolean;
};

export function createChangeMark(doc: Document, className: string): ChangeMark {
  const element = makeElement(doc, "span", className);
  let shownKey: string | undefined;
  return {
    element,
    update: (mark) => {
      const isNewlyShown = mark !== undefined && mark.key !== shownKey;
      shownKey = mark?.key;
      element.textContent = mark?.text ?? "";
      return isNewlyShown;
    },
  };
}
