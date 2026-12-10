/** A screen's panel entrance, which the owner's first input finishes. */

import type { Effects } from "./effects";
import { ENTRANCE, RISE_ID } from "./timings";

/** The parts of the window the entrance listens on for that input. */
export type EntrancePage = Pick<Window, "addEventListener" | "document">;

export type Entrance = {
  /** Enters the panels, given in reading order. */
  readonly enter: (panels: readonly HTMLElement[]) => void;
  /** Whether the element is inside a panel that has not finished entering. */
  readonly isEntering: (element: Element) => boolean;
};

// A pointer that only moves is how the scene's turn is used, so it is not among them.
const FIRST_INPUT = ["keydown", "pointerdown", "wheel", "focusin"] as const;

export function createEntrance(
  page: EntrancePage,
  effects: Effects,
  runs: () => boolean,
): Entrance {
  let entering: { panel: HTMLElement; animation: Animation }[] = [];
  const underWay = ({ animation }: { animation: Animation }) =>
    animation.playState !== "finished" && animation.playState !== "idle";

  const finish = () => {
    for (const { animation } of entering.filter(underWay)) animation.finish();
    entering = [];
  };

  // Capture, and nothing prevented: the key or press still does its own work.
  for (const type of FIRST_INPUT) {
    page.addEventListener(type, finish, { capture: true, passive: true });
  }

  return {
    enter: (panels) => {
      finish();
      if (!runs()) return;
      entering = panels.map((panel, index) => {
        effects.cancelWithin(panel, RISE_ID);
        // A panel that fades in would hide the focus ring inside it, so that one only rises.
        const holdsFocus = panel.contains(page.document.activeElement);
        const from = {
          translate: `0px ${ENTRANCE.risePx}px`,
          ...(holdsFocus ? {} : { opacity: 0 }),
        };
        const to = { translate: "0px 0px", ...(holdsFocus ? {} : { opacity: 1 }) };
        const animation = effects.start(panel, [from, to], {
          duration: ENTRANCE.durationMs,
          easing: ENTRANCE.easing,
          delay: Math.min(index * ENTRANCE.staggerMs, ENTRANCE.maxDelayMs),
          fill: "backwards",
        });
        return { panel, animation };
      });
    },
    isEntering: (element) =>
      entering.some((entry) => underWay(entry) && entry.panel.contains(element)),
  };
}
