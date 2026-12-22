/** A change line's one short rise into its resting place; its words never fade. */

import type { Effects } from "./effects";
import { RISE, RISE_ID } from "./timings";

export type Rise = { readonly rise: (line: HTMLElement) => void };

export function createRise(
  effects: Effects,
  runs: () => boolean,
  isEntering: (element: Element) => boolean,
): Rise {
  return {
    rise: (line) => {
      // A line inside an entering panel arrives with the panel.
      if (!runs() || isEntering(line)) return;
      effects.start(line, [{ translate: `0px ${RISE.risePx}px` }, { translate: "0px 0px" }], {
        id: RISE_ID,
        duration: RISE.durationMs,
        easing: "ease-out",
      });
    },
  };
}
