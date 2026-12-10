import type { Controls } from "../bridge";
import type { Motion, MotionState } from "../motion/index";
import { arrange, makeElement } from "./element";

/** The "Pause motion" control, with the words saying why nothing moves. */
export type PauseControl = {
  element: HTMLElement;
  /** Takes the words of a newer view; the button stays in place. */
  update: (controls: Controls) => void;
};

/**
 * Draws the toggle and, before it, a word for the pause and a word for macOS's setting, each only
 * while it holds. Pressed reads from motion's own state, so the page keeps no second copy of it.
 */
export function createPauseControl(doc: Document, motion: Motion): PauseControl {
  const element = makeElement(doc, "div", "header-motion");
  const button = makeElement(doc, "button", "pause-control");
  button.type = "button";
  button.addEventListener("click", () => motion.togglePaused());
  const paused = makeElement(doc, "span", "motion-word");
  const reduced = makeElement(doc, "span", "motion-word");
  element.append(button);
  let state: MotionState = { paused: false, reduced: false };

  const drawState = (): void => {
    button.setAttribute("aria-pressed", String(state.paused));
    if (!state.paused) paused.remove();
    if (!state.reduced) reduced.remove();
    arrange(element, [
      ...(state.paused ? [paused] : []),
      ...(state.reduced ? [reduced] : []),
      button,
    ]);
  };
  motion.onState((next) => {
    state = next;
    drawState();
  });

  return {
    element,
    update(controls) {
      button.textContent = controls.pause_motion;
      paused.textContent = controls.motion_paused;
      reduced.textContent = controls.motion_reduced;
    },
  };
}
