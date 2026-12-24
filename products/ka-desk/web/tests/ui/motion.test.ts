/** Layer 4: what the motion controller starts, stops and finishes on elements of a real page. */

import { afterEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import type { Line, Part, View } from "../../src/bridge";
import { buttonLabelled, press } from "./support/dom";
import { CONTROLS, PARTS, projectViewOf, REMOVAL, rowOf, sceneOf } from "./support/fixtures";
import { shownElements } from "./support/measure";
import { listView, mountRenderer } from "./support/renderer";
import { everyBody } from "./support/screens";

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
    sun: box(scene, "swell"),
    rays: box(scene, "sweep"),
    ring: box(scene, "spin"),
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
  const elements = [
    parts.scene,
    parts.water,
    parts.sun,
    parts.rays,
    parts.ring,
    parts.ball,
    parts.lantern,
  ];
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
    const { scene, water, sun, rays, ring, ball, lantern } = sceneWithEveryMotion();

    motion.attachScene(scene);

    for (const element of [water, sun, rays, ring, ball, lantern]) {
      expect(only(element).playState).toBe("running");
      expect(timing(element).iterations).toBe(Infinity);
    }
    expect(timing(sun)).toMatchObject({ duration: 6_000, easing: "ease-in-out" });
    expect(timing(rays)).toMatchObject({ duration: 140_000, easing: "linear" });
    expect(timing(ring)).toMatchObject({ duration: 90_000, easing: "linear" });
  });

  it("the_sun_swells_to_1_035_and_back_and_the_rays_and_ring_make_one_full_turn", () => {
    const motion = createMotion(window);
    const { scene, sun, rays, ring } = sceneWithEveryMotion();

    motion.attachScene(scene);

    const frames = (element: Element) => {
      const effect = only(element).effect;
      if (!(effect instanceof KeyframeEffect)) throw new Error("not a keyframe effect");
      return effect.getKeyframes();
    };
    expect(
      frames(sun).map((frame) => [Object.keys(frame).includes("scale"), frame["scale"]]),
    ).toEqual([
      [true, "1"],
      [true, "1.035"],
      [true, "1"],
    ]);
    for (const turning of [rays, ring]) {
      expect(frames(turning).map((frame) => frame["rotate"])).toEqual(["0deg", "360deg"]);
    }
  });

  it("an_element_marked_drift_starts_nothing", () => {
    const motion = createMotion(window);
    const { scene } = sceneWithEveryMotion();
    const drifting = box(scene, "drift");

    motion.attachScene(scene);

    expect(drifting.getAnimations()).toEqual([]);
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

  it("attaching_a_new_scene_cancels_the_recurring_motions_of_the_one_that_left_the_page", () => {
    const motion = createMotion(window);
    const old = sceneWithEveryMotion();
    motion.attachScene(old.scene);
    const left = [old.water, old.sun, old.rays, old.ring, old.ball, old.lantern].map(only);
    old.scene.remove();
    const fresh = sceneWithEveryMotion();

    motion.attachScene(fresh.scene);

    expect(left.map(({ playState }) => playState)).toEqual(left.map(() => "idle"));
    const kept = fresh.scene.getAnimations({ subtree: true });
    expect(kept).toHaveLength(6);
    expect(document.getAnimations().filter((each) => !kept.includes(each))).toEqual([]);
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
    expect(running().length).toBeGreaterThanOrEqual(10);
    running().forEach(partWay);

    stop(motion);

    expect(document.getAnimations()).toEqual([]);
    expect(effects.boxes()).toEqual(effects.atRest);
  });

  it.each([
    ["the toggle", (motion: Motion) => motion.togglePaused()],
    ["reduced motion", (motion: Motion) => motion.setReduced(true)],
  ])("a_turn_that_finished_holding_its_end_is_still_stopped by %s", async (_by, stop) => {
    const motion = createMotion(window);
    const scene = box(document.body, "turn");
    motion.attachScene(scene);
    movePointer(window.innerWidth, 0);
    only(scene).finish();
    await nextFrames();
    stop(motion);
    expect(scene.getAnimations()).toEqual([]);
    expect(getComputedStyle(scene).transform).toBe("none");
  });

  it("starting_again_restarts_the_recurring_motions_and_replays_nothing", () => {
    const motion = createMotion(window);
    const effects = everyEffect(motion);
    effects.start();

    motion.togglePaused();
    motion.togglePaused();

    expect(running()).toHaveLength(6);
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

  // CP-478 asks for the unturned pose whenever the pointer leaves the window, and a browser reports
  // leaving in more than one form; a pointer passing between two elements of the page has not left.
  it.each([
    [
      "a pointerleave on the root",
      () => document.documentElement.dispatchEvent(new PointerEvent("pointerleave")),
    ],
    ["a mouseleave on the document", () => document.dispatchEvent(new MouseEvent("mouseleave"))],
    [
      "a mouseout with nothing it moved to",
      () => document.body.dispatchEvent(new MouseEvent("mouseout", { bubbles: true })),
    ],
  ])("the_scene_returns_unturned_when_the_pointer_leaves_by_%s", async (_how, leave) => {
    const motion = createMotion(window);
    const scene = box(document.body, "turn");
    motion.attachScene(scene);
    movePointer(window.innerWidth, 0);
    only(scene).finish();

    leave();
    only(scene).finish();
    await nextFrames();

    expect(scene.getAnimations()).toEqual([]);
    expect(getComputedStyle(scene).transform).toBe("none");
  });

  it("a_pointer_passing_from_one_element_to_another_keeps_the_turn", async () => {
    const motion = createMotion(window);
    const scene = box(document.body, "turn");
    motion.attachScene(scene);
    movePointer(window.innerWidth, 0);
    only(scene).finish();
    const turned = turnOf(scene);

    scene.dispatchEvent(
      new MouseEvent("mouseout", { bubbles: true, relatedTarget: document.body }),
    );
    await nextFrames();

    expect(turnOf(scene)).toEqual(turned);
    expect(turned.y).toBeCloseTo(7, 1);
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

/* The page wired to motion: the renderer, the header's control and the real controller. */

const MOVING = { reduced_motion: false } as const;

/** A scene with water, the sun group, a running stone's ball and a gate's lanterns. */
function busyScene() {
  const scene = sceneOf({ stones: ["plan"], gates: ["Walk it"] });
  return {
    ...scene,
    objects: scene.objects.map((object) =>
      object.kind === "stone" ? { ...object, running: true } : object,
    ),
  };
}

function partsWith(key: Part["key"], lines: Line[]): Part[] {
  return PARTS.map((part) =>
    part.key === key ? { ...part, lines: [...part.lines, ...lines] } : part,
  );
}

function open(view: Partial<View> = MOVING, parts: Part[] = [...PARTS]) {
  const mounted = mountRenderer();
  mounted.renderer.draw(projectViewOf({ parts, scene: busyScene() }, view));
  return mounted;
}

/** Any key finishes an entrance, as the owner's first input does. */
function firstInput(): void {
  window.dispatchEvent(new KeyboardEvent("keydown", { key: "Shift" }));
}

function pauseControl(root: HTMLElement): HTMLButtonElement {
  const found = buttonLabelled(root, "Pause motion");
  if (found === null) throw new Error("no pause control");
  return found;
}

function targetOf(animation: Animation): HTMLElement {
  const target = (animation.effect as KeyframeEffect).target;
  if (!(target instanceof HTMLElement)) throw new Error("an animation with no element");
  return target;
}

/** The kinds of recurring motion now running, by the mark on the element each moves. */
function recurringKinds(): string[] {
  const kinds = running().map((animation) => targetOf(animation).dataset["motion"] ?? "");
  return [...new Set(kinds)].sort();
}

const EVERY_KIND = ["hop", "spin", "sweep", "swell", "swing", "travel"];

function parts(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>("[data-part]")];
}

function line(root: HTMLElement, text: string): HTMLElement {
  const found = [...root.querySelectorAll<HTMLElement>(".line")].find(
    (each) => each.querySelector(".line-text")?.textContent === text,
  );
  if (found === undefined) throw new Error(`no line ${text}`);
  return found;
}

function expectNothingMoves(root: HTMLElement): void {
  for (const element of shownElements(root)) {
    const style = getComputedStyle(element);
    expect(style.animationName, element.className).toBe("none");
    expect(style.transitionDuration, element.className).toBe("0s");
  }
  expect(running()).toEqual([]);
}

describe("the page wired to motion", () => {
  afterEach(async () => {
    await page.viewport(414, 896);
  });

  it("nothing_runs_on_any_body_with_pause_on_or_with_reduced_motion_on", () => {
    for (const paused of [true, false]) {
      const { root, renderer } = mountRenderer();
      everyBody().forEach((view, index) => {
        renderer.draw({ ...view, revision: index + 1, reduced_motion: !paused });
        if (paused && index === 0) press(pauseControl(root));
        expectNothingMoves(root);
      });
    }
  });

  it("reduced_motion_turned_on_and_off_while_running_stops_and_restarts_only_the_recurring_motions", () => {
    const { root, renderer } = open();
    expect(recurringKinds()).toEqual(expect.arrayContaining(EVERY_KIND));
    const draw = (revision: number, reduced_motion: boolean) =>
      renderer.draw(projectViewOf({ scene: busyScene() }, { revision, reduced_motion }));

    draw(2, true);
    expect(running()).toEqual([]);
    expect(root.querySelector("header")?.textContent).toContain(CONTROLS.motion_reduced);

    draw(3, false);
    expect(recurringKinds()).toEqual(EVERY_KIND);

    press(pauseControl(root));
    draw(4, true);
    draw(5, false);
    expect(running()).toEqual([]);
  });

  it("with_reduced_motion_on_pressing_pause_on_and_off_starts_nothing_and_its_word_stays", () => {
    const { root } = open({ reduced_motion: true });

    for (const pressed of ["true", "false"]) {
      press(pauseControl(root));
      expect(pauseControl(root).getAttribute("aria-pressed")).toBe(pressed);
      expect(root.querySelector("header")?.textContent).toContain(CONTROLS.motion_reduced);
      expect(running()).toEqual([]);
    }
    movePointer(window.innerWidth, 0);
    expect(running()).toEqual([]);
  });

  it("a_confirmation_open_over_the_project_view_runs_no_entrance_and_leaves_pause_last_and_usable", () => {
    const { root } = open();
    firstInput();
    press(root.querySelector(".header-project-name"));
    const layer = root.querySelector<HTMLElement>(".list-layer");
    if (layer === null) throw new Error("no list layer");
    const entering = () => [
      ...parts(root).flatMap((part) => part.getAnimations()),
      ...layer.getAnimations({ subtree: true }),
    ];

    press(buttonLabelled(layer, REMOVAL.label));
    expect(layer.querySelector<HTMLElement>(".removal-confirmation")?.hidden).toBe(false);
    expect(entering()).toEqual([]);
    const banner = [...root.querySelectorAll(":scope > header button")];
    expect(banner.at(-1)).toBe(pauseControl(root));
    expect(pauseControl(root).closest("[inert]")).toBeNull();

    press(pauseControl(root));
    expect(pauseControl(root).getAttribute("aria-pressed")).toBe("true");
    expect(running()).toEqual([]);
    press(buttonLabelled(layer, REMOVAL.keep));
    press(pauseControl(root));
    expect(entering()).toEqual([]);
  });

  it.each([
    "A walk stopped on a question",
    "A walk is gone",
    "A choice only you make",
    "A document waits",
  ])(
    "the_background_keeps_moving_for_each_of_the_four_waiting_kinds_and_stops_under_pause_or_reduced: %s",
    (text) => {
      const waiting = partsWith("waits", [{ key: "item", text }]);
      const { root, renderer } = open(MOVING, waiting);
      firstInput();
      expect(recurringKinds()).toEqual(EVERY_KIND);

      press(pauseControl(root));
      expect(running()).toEqual([]);
      press(pauseControl(root));
      renderer.draw(projectViewOf({ parts: waiting, scene: busyScene() }, { revision: 2 }));
      expect(running()).toEqual([]);
    },
  );

  it("controls_act_and_the_focus_ring_stays_visible_during_the_entrance_a_rise_and_the_turn", async () => {
    await page.viewport(1280, 800);
    const { bridge, root, renderer } = open();
    const copy = buttonLabelled(root, "Copy path");
    if (copy === null) throw new Error("no copy control");
    const panel = copy.closest<HTMLElement>("[data-part]");
    if (panel === null) throw new Error("the control is in no part");
    let calls = 0;
    const actsWithItsRingInView = () => {
      copy.focus({ preventScroll: true });
      copy.click();
      expect(bridge.copyPath).toHaveBeenCalledTimes(++calls);
      expect(getComputedStyle(panel).opacity).toBe("1");
      for (const kind of ["swell", "sweep", "spin"]) {
        const [animation] = root.querySelector(`[data-motion="${kind}"]`)?.getAnimations() ?? [];
        expect(animation?.playState, kind).toBe("running");
      }
      const rect = copy.getBoundingClientRect();
      const middle = rect.top + rect.height / 2;
      for (const x of [rect.left - 4, rect.right + 4]) {
        const hit = document.elementFromPoint(x, middle);
        expect(hit !== null && (hit.contains(copy) || copy.contains(hit))).toBe(true);
      }
    };

    // Focus first, then open: the entrance is under way with focus inside its panel.
    expect(document.activeElement).toBe(root.querySelector(".parts > .part > .lines > .line"));
    expect(panel.getAnimations()).toHaveLength(1);
    actsWithItsRingInView();
    expect(panel.getAnimations()).toHaveLength(0);
    firstInput();

    const changed = partsWith("running", [
      { key: "changed-back", text: "Back", marks_change: true },
    ]);
    renderer.draw(
      projectViewOf({ parts: changed, scene: busyScene() }, { revision: 2, ...MOVING }),
    );
    expect(line(root, "Back").getAnimations()).toHaveLength(1);
    actsWithItsRingInView();

    movePointer(window.innerWidth, 0);
    expect(root.querySelector(".scene")?.getAnimations()).toHaveLength(1);
    actsWithItsRingInView();
  });

  it("opening_a_screen_runs_the_entrance_on_its_panels_in_reading_order", () => {
    open({ reduced_motion: true });
    const stillFocus = document.activeElement?.textContent;

    const { root, renderer } = open();
    expect(parts(root).map((part) => timing(part).delay)).toEqual([0, 60, 120, 180, 240]);
    expect(document.activeElement?.textContent).toBe(stillFocus);

    renderer.draw(listView([rowOf("alpha"), rowOf("beta")], { revision: 2, ...MOVING }));
    const rows = [...root.querySelectorAll(".instance-row")];
    expect(rows.map((row) => timing(row).delay)).toEqual([0, 60]);
  });

  it("a_newer_view_of_the_same_screen_and_project_runs_no_entrance_and_neither_does_the_list_layer", () => {
    const { root, renderer } = open();
    firstInput();
    const entering = () => parts(root).flatMap((part) => part.getAnimations());

    renderer.draw(projectViewOf({ state: "Idle", scene: busyScene() }, { revision: 2, ...MOVING }));
    expect(entering()).toEqual([]);

    press(root.querySelector(".header-project-name"));
    expect(root.querySelector(".list-layer")?.getAnimations({ subtree: true })).toEqual([]);
    root.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(root.querySelector(".list-layer")).toBeNull();
    expect(entering()).toEqual([]);
  });

  it("switching_project_from_the_list_layer_runs_the_entrance_after_focus_has_moved", () => {
    const { root, renderer } = open();
    firstInput();
    press(root.querySelector(".header-project-name"));

    renderer.draw(
      projectViewOf({ project: "another", scene: busyScene() }, { revision: 2, ...MOVING }),
    );

    expect(root.querySelector(".list-layer")).toBeNull();
    for (const part of parts(root)) expect(only(part).playState).toBe("running");
  });

  it("a_change_line_that_appears_in_a_newer_view_rises_once_and_an_age_change_does_not_move_it", () => {
    const withdrawn = (text: string): Line => ({
      key: "changed-withdrawn",
      text,
      marks_change: true,
    });
    const { root, renderer } = open(MOVING, partsWith("stands", [withdrawn("Gone just now")]));
    let revision = 1;
    const draw = (lines: Line[]) =>
      renderer.draw(
        projectViewOf(
          { parts: partsWith("stands", lines), scene: busyScene() },
          { revision: ++revision, ...MOVING },
        ),
      );
    expect(line(root, "Gone just now").getAnimations()).toEqual([]);
    firstInput();

    draw([withdrawn("Gone 1 min ago")]);
    expect(line(root, "Gone 1 min ago").getAnimations()).toEqual([]);

    const back: Line = { key: "changed-back", text: "Back just now", marks_change: true };
    draw([back]);
    const rise = only(line(root, "Back just now"));
    draw([back]);
    expect(only(line(root, "Back just now"))).toBe(rise);

    press(pauseControl(root));
    draw([withdrawn("Gone again")]);
    expect(line(root, "Gone again").getAnimations()).toEqual([]);
  });

  it("the_turn_moves_no_part_no_header_and_no_trail_band", async () => {
    await page.viewport(1280, 800);
    const { root } = open();
    firstInput();
    const still = [...parts(root), ...root.querySelectorAll<HTMLElement>("header, header button")];
    const boxes = () => still.map((element) => element.getBoundingClientRect().toJSON() as unknown);
    const before = boxes();

    movePointer(window.innerWidth, window.innerHeight);
    const scene = root.querySelector(".scene");
    if (scene === null) throw new Error("no scene");
    await only(scene).finished;

    expect(getComputedStyle(scene).transform).not.toBe("none");
    expect(boxes()).toEqual(before);
  });

  it("pausing_mid_motion_leaves_every_element_where_reduced_motion_draws_it", async () => {
    await page.viewport(1280, 800);
    const boxes = (root: HTMLElement) =>
      [...root.querySelectorAll<HTMLElement>("[data-motion], [data-part], .line")].map(
        (element) => element.getBoundingClientRect().toJSON() as unknown,
      );
    const still = boxes(open({ reduced_motion: true }).root);

    const { root } = open();
    movePointer(window.innerWidth, window.innerHeight);
    await nextFrames();
    running().forEach(partWay);
    press(pauseControl(root));

    expect(document.getAnimations()).toEqual([]);
    expect(boxes(root)).toEqual(still);
  });

  it("the_words_and_controls_are_the_same_with_motion_running_and_stopped", () => {
    const read = (root: HTMLElement) => ({
      words: root.querySelector("main")?.textContent,
      controls: [...root.querySelectorAll("button")].map((button) => button.textContent),
    });
    const moving = read(open().root);

    expect(read(open({ reduced_motion: true }).root)).toEqual(moving);
  });
});
