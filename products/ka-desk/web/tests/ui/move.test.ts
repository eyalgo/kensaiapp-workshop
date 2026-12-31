/** Layer 4: the one movement of a stone, started by the motion controller on a real element. */

import { afterEach, describe, expect, it } from "vitest";
import "../../src/style.css";
import type { Line, Part } from "../../src/bridge";
import { createMotion } from "../../src/motion";
import { buttonLabelled } from "./support/dom";
import { PARTS, projectViewOf, sceneOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";

afterEach(() => {
  document.body.replaceChildren();
  delete document.body.dataset["sentinel"];
});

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

/* The page wired to motion: the renderer, the real controller and a mock bridge. */

const MOVING = { reduced_motion: false } as const;

/** A scene of one running stone, `moves` set when the view gives it a movement. */
function oneStone(moves?: string) {
  const scene = sceneOf({ stones: ["plan"], gates: ["Walk it"] });
  return {
    ...scene,
    objects: scene.objects.map((object) =>
      object.kind === "stone"
        ? { ...object, running: true, ...(moves === undefined ? {} : { moves }) }
        : object,
    ),
  };
}

function partsWith(lines: Line[]): Part[] {
  return PARTS.map((part) =>
    part.key === "running" ? { ...part, lines: [...part.lines, ...lines] } : part,
  );
}

function open(lines: Line[]) {
  const mounted = mountRenderer();
  mounted.renderer.draw(projectViewOf({ parts: partsWith(lines), scene: oneStone() }, MOVING));
  return mounted;
}

function drawn(root: HTMLElement, text: string): HTMLElement {
  const found = [...root.querySelectorAll<HTMLElement>(".line")].find(
    (each) => each.querySelector(".line-text")?.textContent === text,
  );
  if (found === undefined) throw new Error(`no line ${text}`);
  return found;
}

function stoneOf(root: HTMLElement): HTMLElement {
  const found = root.querySelector<HTMLElement>('[data-scene-object="stone"]');
  if (found === null) throw new Error("no stone");
  return found;
}

describe("the page wired to a stone's movement", () => {
  it("a_view_whose_step_line_words_differ_but_gives_no_stone_moves_starts_no_movement", () => {
    const { root, renderer } = open([{ key: "step-0", text: "Step: plan" }]);

    renderer.draw(
      projectViewOf(
        { parts: partsWith([{ key: "step-0", text: "Step: review" }]), scene: oneStone() },
        { revision: 2, ...MOVING },
      ),
    );

    expect(drawn(root, "Step: review")).toBeDefined();
    expect(stoneOf(root).getAnimations()).toEqual([]);
  });

  it("while_a_stone_moves_and_a_change_line_rises_a_control_acts_at_the_press_focus_ring_stays_visible_and_the_page_is_not_reloaded", () => {
    const { bridge, root, renderer } = open([]);
    // Any key finishes the entrance, as the owner's first input does.
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Shift" }));
    const sentinel = "kept";
    document.body.dataset["sentinel"] = sentinel;
    const copy = buttonLabelled(root, "Copy path");
    if (copy === null) throw new Error("no copy control");

    renderer.draw(
      projectViewOf(
        {
          parts: partsWith([{ key: "changed-back", text: "Back", marks_change: true }]),
          scene: oneStone("mark-5"),
        },
        { revision: 2, ...MOVING },
      ),
    );

    expect(stoneOf(root).getAnimations()).toHaveLength(1);
    expect(drawn(root, "Back").getAnimations()).toHaveLength(1);
    copy.focus({ preventScroll: true });
    copy.click();
    expect(bridge.copyPath).toHaveBeenCalledTimes(1);
    const rect = copy.getBoundingClientRect();
    const middle = rect.top + rect.height / 2;
    for (const x of [rect.left - 4, rect.right + 4]) {
      const hit = document.elementFromPoint(x, middle);
      expect(hit !== null && (hit.contains(copy) || copy.contains(hit))).toBe(true);
    }
    expect(document.activeElement).toBe(copy);
    expect(document.body.dataset["sentinel"]).toBe(sentinel);
  });

  it("a_moving_stone_carries_its_words_through_its_lift", () => {
    const { root, renderer } = open([]);
    renderer.draw(
      projectViewOf(
        { parts: partsWith([]), scene: oneStone("mark-5") },
        { revision: 2, ...MOVING },
      ),
    );

    const stone = stoneOf(root);
    const words = stone.querySelector(".scene-stone-words");
    expect(words?.textContent).toBe("plan");
    expect(stone.getAnimations()).toHaveLength(1);
    expect(words?.getAnimations()).toEqual([]);
  });

  it("a_newer_view_100_ms_into_a_stones_movement_neither_restarts_nor_stops_it", () => {
    const marked = (age: string): Line => ({
      key: "step-0",
      text: "Step: review",
      mark: { key: "mark-5", text: `Updated · ${age}` },
    });
    const { root, renderer } = open([]);
    renderer.draw(
      projectViewOf(
        { parts: partsWith([marked("just now")]), scene: oneStone("mark-5") },
        { revision: 2, ...MOVING },
      ),
    );
    const movement = only(stoneOf(root));
    movement.pause();
    movement.currentTime = 100;
    movement.play();

    renderer.draw(
      projectViewOf(
        { parts: partsWith([marked("1 min ago")]), scene: oneStone() },
        { revision: 3, ...MOVING },
      ),
    );

    expect(stoneOf(root).getAnimations()).toEqual([movement]);
    expect(movement.playState).toBe("running");
    expect(Number(movement.currentTime)).toBeGreaterThanOrEqual(100);
  });

  it("with_pause_or_reduced_motion_a_view_that_moves_a_stone_and_adds_a_reading_line_starts_no_animation", () => {
    for (const stopped of ["paused", "reduced"] as const) {
      const motionSetting = { reduced_motion: stopped === "reduced" };
      const { root, renderer } = mountRenderer();
      renderer.draw(projectViewOf({ parts: partsWith([]), scene: oneStone() }, motionSetting));
      if (stopped === "paused") buttonLabelled(root, "Pause motion")?.click();

      renderer.draw(
        projectViewOf(
          {
            parts: partsWith([
              {
                key: "changed-walk-states-withdrawn",
                text: "Withdrawn · just now",
                marks_change: true,
              },
            ]),
            scene: oneStone("mark-5"),
          },
          { revision: 2, ...motionSetting },
        ),
      );

      const stone = stoneOf(root);
      expect(stone.getAnimations(), stopped).toEqual([]);
      expect(getComputedStyle(stone).translate, stopped).toBe("none");
      const line = drawn(root, "Withdrawn · just now");
      expect(line.getAnimations(), stopped).toEqual([]);
      expect(getComputedStyle(line).opacity, stopped).toBe("1");
    }
  });
});
