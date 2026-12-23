import type { View } from "../bridge";

/** One body of the window, drawn once and then updated in place by each newer view of its screen. */
export type BodyPanel = {
  element: HTMLElement;
  /** Where focus lands when this body opens: a reading node or control, or null with no target. */
  firstControl: () => HTMLElement | null;
  /** The reading panels that enter when this body opens, in reading order. */
  panels: () => readonly HTMLElement[];
  /** Takes a newer view of the same screen; its controls, focus and an open confirmation stay. */
  update: (view: View) => void;
};
