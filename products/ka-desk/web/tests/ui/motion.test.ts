/** Layer 4: what the motion controller starts, stops and finishes on elements of a real page. */

import { afterEach, describe, expect, it } from "vitest";

import { createMotion, type Motion } from "../../src/motion";

afterEach(() => document.body.replaceChildren());

function box(parent: HTMLElement, motion?: string): HTMLElement {
  const element = document.createElement("div");
  element.style.cssText = "width:80px;height:20px";
  if (motion !== undefined) element.dataset["motion"] = motion;
  parent.append(element);
  return element;
}

function sceneWithEveryMotion() {
  const scene = box(document.body, "turn");
  return {
    scene,
    water: box(scene, "travel"),
    clouds: [box(scene, "drift"), box(scene, "drift")] as const,
    ball: box(scene, "hop"),
    lantern: box(scene, "swing"),
  };
}

function panels(count: number): HTMLElement[] {
  return Array.from({ length: count }, () => {
    const panel = box(document.body);
    panel.append(document.createElement("button"));
    return panel;
  });
}

function running(): Animation[] {
  return document.getAnimations().filter((animation) => animation.playState === "running");
}

function only(element: Element): Animation {
  const [animation, ...others] = element.getAnimations();
  if (animation === undefined || others.length > 0) {
    throw new Error(`expected one animation, found ${element.getAnimations().length}`);
  }
  return animation;
}

function timing(element: Element): EffectTiming {
  const effect = only(element).effect;
  if (effect === null) throw new Error("the animation has no effect");
  return effect.getTiming();
}

function partWay(animation: Animation): void {
  animation.pause();
  animation.currentTime = 300;
  animation.play();
}

function movePointer(x: number, y: number): void {
  window.dispatchEvent(new PointerEvent("pointermove", { clientX: x, clientY: y }));
}

/** The degrees the element is turned about each axis, from a `rotateX() rotateY()` transform. */
function turnOf(element: Element): { x: number; y: number } {
  const matrix = new DOMMatrix(getComputedStyle(element).transform);
  const degrees = 180 / Math.PI;
  return {
    x: Math.atan2(matrix.m23, matrix.m22) * degrees,
    y: Math.atan2(matrix.m31, matrix.m11) * degrees,
  };
}

function nextFrames(): Promise<void> {
  return new Promise((resolve) =>
    requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
  );
}

/** Every effect under way at once: the recurring motions, a turn, an entrance and a rise. */
function everyEffect(motion: Motion) {
  const parts = sceneWithEveryMotion();
  const entering = panels(2);
  const line = box(document.body);
  const elements = [parts.scene, parts.water, ...parts.clouds, parts.ball, parts.lantern];
  const all = [...elements, ...entering, line];
  const boxes = () => all.map((element) => element.getBoundingClientRect().toJSON() as unknown);
  const atRest = boxes();
  const start = () => {
    motion.attachScene(parts.scene);
    movePointer(window.innerWidth, window.innerHeight);
    motion.enter(entering);
    motion.rise(line);
  };
  return { ...parts, entering, line, boxes, atRest, start };
}

describe("recurring motions", () => {
  it("an_attached_scene_runs_each_marked_recurring_motion_without_end", () => {
    const motion = createMotion(window);
    const { scene, water, clouds, ball, lantern } = sceneWithEveryMotion();

    motion.attachScene(scene);

    for (const element of [water, ...clouds, ball, lantern]) {
      expect(only(element).playState).toBe("running");
      expect(timing(element).iterations).toBe(Infinity);
    }
    const periods = clouds.map((cloud) => Number(timing(cloud).duration));
    expect(new Set(periods).size).toBe(2);
    for (const period of periods) {
      expect(period).toBeGreaterThanOrEqual(38_000);
      expect(period).toBeLessThanOrEqual(60_000);
    }
  });

  it("attaching_again_restarts_nothing", () => {
    const motion = createMotion(window);
    const { scene, water, ball } = sceneWithEveryMotion();
    motion.attachScene(scene);
    const before = [only(water), only(ball)];
    const added = box(scene, "swing");

    motion.attachScene(scene);

    expect(only(water)).toBe(before[0]);
    expect(only(ball)).toBe(before[1]);
    expect(only(added).playState).toBe("running");
  });

  it("a_scene_attached_while_stopped_starts_when_motion_starts", () => {
    const motion = createMotion(window);
    const { scene, water } = sceneWithEveryMotion();
    motion.setReduced(true);

    motion.attachScene(scene);
    expect(running()).toEqual([]);
    motion.setReduced(false);

    expect(only(water).playState).toBe("running");
  });
});

describe("stopping", () => {
  it.each([
    ["the toggle", (motion: Motion) => motion.togglePaused()],
    ["reduced motion", (motion: Motion) => motion.setReduced(true)],
  ])("stopping_cancels_every_animation_and_leaves_each_element_at_rest by %s", (_by, stop) => {
    const motion = createMotion(window);
    const effects = everyEffect(motion);
    effects.start();
    expect(running().length).toBeGreaterThanOrEqual(9);
    running().forEach(partWay);

    stop(motion);

    expect(document.getAnimations()).toEqual([]);
    expect(effects.boxes()).toEqual(effects.atRest);
  });

  it("starting_again_restarts_the_recurring_motions_and_replays_nothing", () => {
    const motion = createMotion(window);
    const effects = everyEffect(motion);
    effects.start();

    motion.togglePaused();
    motion.togglePaused();

    expect(running()).toHaveLength(5);
    for (const element of [...effects.entering, effects.line, effects.scene]) {
      expect(element.getAnimations()).toEqual([]);
    }
  });
});

describe("pointer turn", () => {
  it("the_scene_turns_toward_the_pointer_never_past_seven_degrees_and_back_when_it_leaves", async () => {
    const motion = createMotion(window);
    const scene = box(document.body, "turn");
    motion.attachScene(scene);
    const { innerWidth: width, innerHeight: height } = window;
    const settle = (x: number, y: number) => {
      movePointer(x, y);
      only(scene).finish();
      return turnOf(scene);
    };

    expect(settle(width, height / 2).y).toBeCloseTo(7, 1);
    expect(settle(0, height / 2).y).toBeCloseTo(-7, 1);
    expect(settle(width / 2, height).x).toBeCloseTo(-7, 1);
    expect(settle(width / 2, 0).x).toBeCloseTo(7, 1);
    const outside = settle(width * 3, height * 3);
    expect(Math.abs(outside.x)).toBeLessThanOrEqual(7.01);
    expect(Math.abs(outside.y)).toBeLessThanOrEqual(7.01);
    expect(timing(scene).duration).toBe(300);

    document.documentElement.dispatchEvent(new MouseEvent("mouseleave"));
    only(scene).finish();
    await nextFrames();

    expect(scene.getAnimations()).toEqual([]);
  });

  it("a_pointer_move_while_stopped_starts_no_turn", () => {
    const motion = createMotion(window);
    const scene = box(document.body, "turn");
    motion.attachScene(scene);
    motion.togglePaused();

    movePointer(0, 0);

    expect(scene.getAnimations()).toEqual([]);
  });
});

describe("panel entrance", () => {
  it("the_entrance_runs_panel_by_panel_with_the_capped_delay", () => {
    const motion = createMotion(window);
    const entering = panels(7);

    motion.enter(entering);

    expect(entering.map((panel) => timing(panel).delay)).toEqual([0, 60, 120, 180, 240, 300, 300]);
    for (const panel of entering) {
      expect(timing(panel).duration).toBe(800);
      only(panel).pause();
      only(panel).currentTime = 0;
      expect(getComputedStyle(panel).opacity).toBe("0");
      expect(getComputedStyle(panel).translate).toBe("0px 22px");
    }
  });

  it("an_entrance_asked_while_stopped_starts_nothing", () => {
    const motion = createMotion(window);
    motion.togglePaused();

    motion.enter(panels(3));

    expect(document.getAnimations()).toEqual([]);
  });

  it.each(["keydown", "pointerdown", "wheel", "focusin"])(
    "a_key_a_press_a_wheel_or_a_focus_change_finishes_the_entrance_and_a_pointer_move_does_not: %s",
    (type) => {
      const motion = createMotion(window);
      const entering = panels(3);
      motion.enter(entering);

      movePointer(10, 10);
      expect(running()).toHaveLength(3);
      const input = new Event(type, { bubbles: true, cancelable: true });
      document.body.dispatchEvent(input);

      expect(running()).toEqual([]);
      for (const panel of entering) {
        expect(getComputedStyle(panel).opacity).toBe("1");
        expect(getComputedStyle(panel).translate).toBe("none");
      }
      expect(input.defaultPrevented).toBe(false);
    },
  );

  it("the_panel_holding_focus_enters_at_full_opacity", () => {
    const motion = createMotion(window);
    const entering = panels(2);
    entering[1]?.querySelector("button")?.focus();

    motion.enter(entering);

    const [other, focused] = entering.map((panel) => {
      only(panel).pause();
      only(panel).currentTime = 0;
      const { opacity, translate } = getComputedStyle(panel);
      return { opacity, translate };
    });
    expect(other?.opacity).toBe("0");
    expect(focused?.opacity).toBe("1");
    expect(focused?.translate).toBe("0px 22px");
  });
});

describe("change line rise", () => {
  it("a_rise_moves_once_within_240_ms_and_stays_opaque", () => {
    const motion = createMotion(window);
    const line = box(document.body);

    motion.rise(line);

    expect(timing(line).duration).toBe(240);
    expect(timing(line).iterations).toBe(1);
    expect(timing(line).delay).toBe(0);
    only(line).pause();
    only(line).currentTime = 0;
    expect(getComputedStyle(line).translate).toBe("0px 8px");
    expect(getComputedStyle(line).opacity).toBe("1");
    only(line).finish();
    expect(getComputedStyle(line).translate).toBe("none");
  });

  it("no_rise_starts_while_stopped_or_inside_an_entering_panel_and_an_entrance_cancels_a_rise_inside_it", () => {
    const motion = createMotion(window);
    const [panel] = panels(1);
    if (panel === undefined) throw new Error("no panel");
    const line = box(panel);

    motion.rise(line);
    motion.enter([panel]);
    expect(line.getAnimations()).toEqual([]);
    motion.rise(line);
    expect(line.getAnimations()).toEqual([]);

    only(panel).finish();
    motion.rise(line);
    expect(only(line).playState).toBe("running");

    motion.togglePaused();
    motion.rise(line);
    expect(line.getAnimations()).toEqual([]);
  });
});

describe("no flash", () => {
  it("no_keyframe_holds_a_colour_and_only_the_entrance_holds_opacity", () => {
    const motion = createMotion(window);
    const effects = everyEffect(motion);
    effects.start();

    for (const animation of document.getAnimations()) {
      const effect = animation.effect;
      if (!(effect instanceof KeyframeEffect)) throw new Error("not a keyframe effect");
      const frames = effect.getKeyframes();
      const properties = frames.flatMap((frame) => Object.keys(frame));
      // The water lines' `background-position` is movement, not colour.
      const painted = properties.filter(
        (name) => /color|filter|^background/i.test(name) && !name.startsWith("backgroundPosition"),
      );
      expect(painted).toEqual([]);
      if (properties.includes("opacity")) {
        expect(effects.entering).toContain(effect.target);
        expect(frames.map((frame) => Number(frame["opacity"]))).toEqual([0, 1]);
      }
    }
  });
});
