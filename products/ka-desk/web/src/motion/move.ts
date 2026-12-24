/** A stone's one movement, played for each key the view gives it; its ball rides along. */

import type { Effects } from "./effects";
import { MOVE } from "./timings";

export type Move = { readonly move: (object: HTMLElement, key: string) => void };

/**
 * The movement of one stone: a lift off its place and back, `translate` only, so its place, depth
 * and colour stay as the stylesheet draws them and the ball inside it keeps hopping.
 */
export function createMove(effects: Effects, runs: () => boolean): Move {
  const seen = new WeakMap<Element, string>();
  const underway = new WeakSet<Element>();
  return {
    move: (object, key) => {
      if (seen.get(object) === key) return;
      // A key met while motion is stopped, or while a movement runs, is never played later.
      seen.set(object, key);
      if (!runs() || underway.has(object)) return;
      const animation = effects.start(
        object,
        [
          { translate: "0px 0px" },
          { translate: `0px ${-MOVE.liftPx}px` },
          { translate: "0px 0px" },
        ],
        { duration: MOVE.durationMs, easing: "ease-in-out" },
      );
      underway.add(object);
      const done = () => underway.delete(object);
      animation.addEventListener("finish", done);
      animation.addEventListener("cancel", done);
    },
  };
}
