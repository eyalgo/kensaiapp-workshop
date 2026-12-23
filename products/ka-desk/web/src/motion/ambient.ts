/** The scene's recurring motions, on the elements the view marks with `data-motion`. */

import type { Effects } from "./effects";
import { BALL_HOP, LANTERN_SWING, RAYS_SWEEP, RING_SPIN, SUN_SWELL, WATER } from "./timings";

export type Ambient = {
  /** Starts what is marked inside the scene and not already moving. */
  readonly attach: (scene: HTMLElement) => void;
  /** Starts every attached scene's motions again after a stop. */
  readonly resume: () => void;
  /** Forgets what was moving; the caller has cancelled it. */
  readonly halt: () => void;
};

type Recurring = { keyframes: Keyframe[]; options: KeyframeAnimationOptions };

const KINDS = ["travel", "swell", "sweep", "spin", "hop", "swing"] as const;
type Kind = (typeof KINDS)[number];

/** One full turn, 360deg looking the same as rest, so a cancel at any moment lands on rest. */
function turn(durationMs: number): Recurring {
  return {
    keyframes: [{ rotate: "0deg" }, { rotate: "360deg" }],
    options: { duration: durationMs, iterations: Infinity, easing: "linear" },
  };
}

/**
 * Each list starts and ends at the resting pose, so a cancel at any moment lands on rest. They move
 * `translate`, `rotate` and `scale`, never `transform`, which already places an object in depth.
 */
function recurring(kind: Kind): Recurring {
  const endless = { iterations: Infinity, easing: "ease-in-out" };
  switch (kind) {
    case "travel":
      return {
        keyframes: [{ backgroundPosition: "0 0" }, { backgroundPosition: `0 ${WATER.travelPx}px` }],
        options: { duration: WATER.durationMs, iterations: Infinity, easing: "linear" },
      };
    case "swell":
      return {
        keyframes: [{ scale: "1" }, { scale: String(SUN_SWELL.scale) }, { scale: "1" }],
        options: { ...endless, duration: SUN_SWELL.durationMs },
      };
    case "sweep":
      return turn(RAYS_SWEEP.durationMs);
    case "spin":
      return turn(RING_SPIN.durationMs);
    case "hop":
      return {
        keyframes: [
          { translate: "0px 0px" },
          { translate: `0px -${BALL_HOP.heightPx}px` },
          { translate: "0px 0px" },
        ],
        options: { ...endless, duration: BALL_HOP.durationMs },
      };
    case "swing": {
      const { degrees, durationMs } = LANTERN_SWING;
      return {
        keyframes: [0, degrees, 0, -degrees, 0].map((angle) => ({ rotate: `${angle}deg` })),
        options: { ...endless, duration: durationMs },
      };
    }
  }
}

export function createAmbient(effects: Effects, runs: () => boolean): Ambient {
  const scenes = new Set<HTMLElement>();
  const moving = new Map<Element, Animation>();

  const start = (scene: HTMLElement) => {
    for (const kind of KINDS) {
      scene.querySelectorAll(`[data-motion="${kind}"]`).forEach((element) => {
        if (moving.has(element)) return;
        const { keyframes, options } = recurring(kind);
        moving.set(element, effects.start(element, keyframes, options));
      });
    }
  };

  // A view that drops a mark or a whole scene leaves its endless animation behind otherwise.
  const forgetRemoved = (kept: HTMLElement) => {
    for (const scene of scenes) {
      if (scene !== kept && !scene.isConnected) scenes.delete(scene);
    }
    for (const [element, animation] of moving) {
      if (element.isConnected || kept.contains(element)) continue;
      animation.cancel();
      moving.delete(element);
    }
  };

  return {
    attach: (scene) => {
      forgetRemoved(scene);
      scenes.add(scene);
      if (runs()) start(scene);
    },
    resume: () => {
      for (const scene of scenes) {
        if (scene.isConnected) start(scene);
      }
    },
    halt: () => moving.clear(),
  };
}
