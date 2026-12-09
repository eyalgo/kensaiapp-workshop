import type { View } from "../bridge";

/** One body of the window, drawn once and then updated in place by each newer view of its screen. */
export type BodyPanel = {
  element: HTMLElement;
  /** Where focus lands when this body appears, or null when the body offers no control. */
  firstControl: () => HTMLElement | null;
  /** Takes a newer view of the same screen; its controls, focus and an open confirmation stay. */
  update: (view: View) => void;
};
