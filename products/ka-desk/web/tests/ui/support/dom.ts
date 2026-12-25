import { createMotion } from "../../../src/motion";
import { createAnnouncer } from "../../../src/view/announcer";
import { fakeBridge } from "./fixtures";

/** A fresh document with the announcer in it, and the bridge and announcer a view draws against. */
export function mount() {
  const bridge = fakeBridge();
  const announcer = createAnnouncer(document);
  document.body.replaceChildren(announcer.element);
  return { bridge, announcer, surface: { bridge, announcer, motion: createMotion(window) } };
}

/** Focuses a button and clicks it, as a person pressing it would. */
export function press(element: Element | null | undefined): HTMLButtonElement {
  if (!(element instanceof HTMLButtonElement)) throw new Error("no button there");
  element.focus();
  element.click();
  return element;
}

/** The first element inside `within` that matches `selector`; throws when nothing does. */
export function elementIn(within: ParentNode, selector: string): HTMLElement {
  const element = within.querySelector(selector);
  if (!(element instanceof HTMLElement)) throw new Error(`nothing matches ${selector}`);
  return element;
}

/** Waits for the promises a click started to settle. */
export const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

/** The button with exactly this label inside the element, or null. */
export function buttonLabelled(within: ParentNode, label: string): HTMLButtonElement | null {
  return [...within.querySelectorAll("button")].find((b) => b.textContent === label) ?? null;
}
