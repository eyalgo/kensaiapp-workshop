/** Layer 4: the one movement of a stone, started by the motion controller on a real element. */

import { afterEach, describe, expect, it } from "vitest";
import "../../src/style.css";
import { createMotion } from "../../src/motion";

afterEach(() => document.body.replaceChildren());

function box(parent: HTMLElement, motion?: string): HTMLElement {
  const element = document.createElement("div");
  element.style.cssText = "width:80px;height:20px";
  if (motion !== undefined) element.dataset["motion"] = motion;
  parent.append(element);
  return element;
}

function only(element: Element): Animation {
  const [animation, ...others] = element.getAnimations();
  if (animation === undefined || others.length > 0) {
    throw new Error(`expected one animation, found ${element.getAnimations().length}`);
  }
  return animation;
}

function effectOf(element: Element): KeyframeEffect {
  const effect = only(element).effect;
  if (!(effect instanceof KeyframeEffect)) throw new Error("the animation has no keyframes");
  return effect;
}

/** A stone with the ball that stands on it, and a gate beside it. */
function stoneAndGate() {
  const scene = box(document.body, "turn");
  const stone = box(scene);
  const ball = box(stone, "hop");
  const gate = box(scene);
  return { scene, stone, ball, gate };
}

/** A `translate` value the browser may write as one length, `0px`, or two, `0px 0px`. */
function atRest(translate: unknown): boolean {
  return (
    typeof translate === "string" && translate.split(" ").every((part) => parseFloat(part) === 0)
  );
}

const KEYFRAME_FIELDS = new Set(["offset", "computedOffset", "easing", "composite"]);

describe("a stone's movement", () => {
  it("a_stone_movement_is_one_translate_only_animation_that_ends_at_rest_within_240_ms", () => {
    const motion = createMotion(window);
    const stone = box(document.body);

    motion.move(stone, "mark-1");

    const effect = effectOf(stone);
    expect(effect.getTiming().duration).toBe(240);
    expect(effect.getTiming().iterations).toBe(1);
    expect(effect.getTiming().delay).toBe(0);
    expect(effect.getComputedTiming().endTime).toBeLessThanOrEqual(240);
    const keyframes = effect.getKeyframes();
    for (const keyframe of keyframes) {
      const properties = Object.keys(keyframe).filter((name) => !KEYFRAME_FIELDS.has(name));
      expect(properties).toEqual(["translate"]);
    }
    expect(atRest(keyframes.at(0)?.["translate"])).toBe(true);
    expect(atRest(keyframes.at(-1)?.["translate"])).toBe(true);
    const animation = only(stone);
    animation.finish();
    expect(animation.playState).toBe("finished");
    expect(getComputedStyle(stone).translate).toBe("none");
  });

  it("no_keyframe_of_the_movement_holds_a_colour_or_an_opacity", () => {
    const motion = createMotion(window);
    const stone = box(document.body);

    motion.move(stone, "mark-1");

    for (const keyframe of effectOf(stone).getKeyframes()) {
      expect(Object.keys(keyframe)).not.toContain("opacity");
      expect(Object.keys(keyframe)).not.toContain("backgroundColor");
      expect(Object.keys(keyframe)).not.toContain("color");
      expect(Object.keys(keyframe)).not.toContain("boxShadow");
    }
    only(stone).pause();
    only(stone).currentTime = 120;
    expect(getComputedStyle(stone).opacity).toBe("1");
  });

  it("the_balls_hop_keeps_running_and_no_other_scene_object_gets_an_animation", () => {
    const motion = createMotion(window);
    const { scene, stone, ball, gate } = stoneAndGate();
    motion.attachScene(scene);
    const hop = only(ball);

    motion.move(stone, "mark-1");

    expect(only(stone).playState).toBe("running");
    expect(only(ball)).toBe(hop);
    expect(hop.playState).toBe("running");
    expect(hop.effect?.getTiming().iterations).toBe(Infinity);
    expect(gate.getAnimations()).toEqual([]);
  });

  it("the_same_key_again_plays_nothing", () => {
    const motion = createMotion(window);
    const stone = box(document.body);
    motion.move(stone, "mark-1");
    only(stone).finish();

    motion.move(stone, "mark-1");

    expect(stone.getAnimations()).toEqual([]);
  });

  it("another_key_while_the_first_runs_neither_restarts_nor_cancels_it", () => {
    const motion = createMotion(window);
    const stone = box(document.body);
    motion.move(stone, "mark-1");
    const first = only(stone);

    motion.move(stone, "mark-2");

    expect(only(stone)).toBe(first);
    expect(first.playState).toBe("running");
    first.finish();
    motion.move(stone, "mark-2");
    expect(stone.getAnimations()).toEqual([]);
  });

  it("a_key_seen_on_one_stone_does_not_suppress_another_stone", () => {
    const motion = createMotion(window);
    const one = box(document.body);
    const other = box(document.body);

    motion.move(one, "mark-1");
    motion.move(other, "mark-1");

    expect(only(one).playState).toBe("running");
    expect(only(other).playState).toBe("running");
    expect(only(one)).not.toBe(only(other));
  });

  it("with_pause_or_reduced_motion_no_animation_runs_and_resuming_plays_nothing_for_that_key", () => {
    const motion = createMotion(window);
    const paused = box(document.body);
    const reduced = box(document.body);

    motion.togglePaused();
    motion.move(paused, "mark-1");
    motion.togglePaused();
    motion.move(paused, "mark-1");
    expect(paused.getAnimations()).toEqual([]);

    motion.setReduced(true);
    motion.move(reduced, "mark-2");
    motion.setReduced(false);
    motion.move(reduced, "mark-2");
    expect(reduced.getAnimations()).toEqual([]);
  });

  it("pausing_120_ms_into_a_movement_leaves_no_running_animation_the_object_at_its_place_and_unpausing_plays_nothing", () => {
    const motion = createMotion(window);
    const stone = box(document.body);
    motion.move(stone, "mark-1");
    only(stone).pause();
    only(stone).currentTime = 120;
    only(stone).play();

    motion.togglePaused();

    expect(stone.getAnimations()).toEqual([]);
    expect(getComputedStyle(stone).translate).toBe("none");
    motion.togglePaused();
    motion.move(stone, "mark-1");
    expect(stone.getAnimations()).toEqual([]);
  });
});
