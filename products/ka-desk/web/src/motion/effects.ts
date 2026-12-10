/**
 * Every animation the page runs, started here so that stopping reaches each one. Stopping cancels
 * rather than pauses: a cancelled animation leaves its element where the stylesheet draws it, and a
 * paused one would be frozen part way.
 */
export type Effects = {
  readonly start: (
    element: Element,
    keyframes: Keyframe[],
    options: KeyframeAnimationOptions,
  ) => Animation;
  /** Cancels the animations of this `id` on `root` or inside it. */
  readonly cancelWithin: (root: Element, id: string) => void;
  readonly cancelAll: () => void;
};

export function createEffects(): Effects {
  const held = new Map<Animation, Element>();
  const cancel = (animation: Animation) => {
    animation.cancel();
    held.delete(animation);
  };
  return {
    start: (element, keyframes, options) => {
      const animation = element.animate(keyframes, options);
      held.set(animation, element);
      animation.addEventListener("cancel", () => held.delete(animation));
      // One that fills forwards still moves its element once finished, so a stop must reach it.
      if (options.fill !== "forwards") {
        animation.addEventListener("finish", () => held.delete(animation));
      }
      return animation;
    },
    cancelWithin: (root, id) => {
      for (const [animation, element] of held) {
        if (animation.id === id && root.contains(element)) cancel(animation);
      }
    },
    cancelAll: () => {
      for (const animation of held.keys()) cancel(animation);
    },
  };
}
