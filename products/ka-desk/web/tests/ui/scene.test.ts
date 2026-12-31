import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import type { Scene } from "../../src/bridge";
import type { Motion } from "../../src/motion";
import { createScene } from "../../src/view/scene";
import {
  DONE_THEN_RUNNING,
  FIRST_USE,
  projectViewOf,
  rowOf,
  sceneOf,
  viewOf,
} from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";
import {
  IN_FLIGHT,
  bottoms,
  drawScene,
  expectStrictlyRising,
  marks,
  objects,
  one,
  plane,
  plates,
  running,
  sceneElement,
  stoneWords,
} from "./support/scene";

const FIXED = ["sky", "water", "horizon"] as const;
const SUN_GROUP = ["rays", "ring", "sun"] as const;

afterEach(() => document.body.replaceChildren());

/** Which of the sun, its rays and its ring, and the plane, the scene draws. */
function drawnGroup(root: HTMLElement): string[] {
  const scene = sceneElement(root);
  const kinds = SUN_GROUP.filter((kind) => scene.querySelector(`[data-scene-object="${kind}"]`));
  return plane(root) === null ? [...kinds] : [...kinds, "plane"];
}

/** The same object's box in the view `before` and the view `after`, by kind and name. */
function boxOf(root: HTMLElement, kind: string, name: string): string {
  const found = objects(root).find(
    (element) => element.dataset["sceneObject"] === kind && element.dataset["sceneFor"] === name,
  );
  expect(found, `${kind} ${name}`).toBeDefined();
  return JSON.stringify((found as HTMLElement).getBoundingClientRect());
}

function described(root: HTMLElement) {
  return objects(root).map((element) => [
    element.dataset["sceneObject"],
    element.dataset["sceneFor"],
  ]);
}

const DONE_PLAN: Scene = {
  path: true,
  objects: [{ key: "stone-0", kind: "stone", name: "plan", words: "plan", done: true }],
};

describe("the scene the project view draws", () => {
  it("the_project_view_draws_one_scene_with_sky_horizon_and_water", () => {
    const { root } = drawScene(IN_FLIGHT);
    const scene = sceneElement(root);
    for (const kind of ["sky", "horizon", "water"]) {
      expect(scene.contains(one(root, kind)), kind).toBe(true);
    }
    const view = root.querySelector(".project-view");
    expect(scene.parentElement).toBe(view);
    expect(view?.firstElementChild).toBe(scene);
  });

  it("the_first_use_body_and_the_project_list_draw_no_scene", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(FIRST_USE));
    expect(root.querySelector("[data-scene]")).toBeNull();
    renderer.draw({ ...listView([rowOf("alpha")]), revision: 2 });
    expect(root.querySelector("[data-scene]")).toBeNull();
    renderer.draw({ ...projectViewOf({ scene: IN_FLIGHT }), revision: 3 });
    expect(root.querySelector("[data-scene]")).not.toBeNull();
    renderer.draw({ ...listView([rowOf("alpha")]), revision: 4 });
    expect(root.querySelector("[data-scene]")).toBeNull();
  });

  it("the_objects_come_in_the_given_order_with_their_kind_and_name", () => {
    expect(described(drawScene(IN_FLIGHT).root)).toEqual([
      ["stone", "plan"],
      ["stone", "review"],
      ["gate", "Walk it"],
      ["post", "Harbour gate"],
    ]);
    // The page sorts nothing: an order the core would not send is drawn as it came.
    const reversed = { path: true, objects: [...IN_FLIGHT.objects].reverse() };
    expect(described(drawScene(reversed).root).map(([, name]) => name)).toEqual([
      "Harbour gate",
      "Walk it",
      "review",
      "plan",
    ]);
  });

  it("no_road_is_ever_drawn", () => {
    for (const path of [true, false]) {
      const { root } = drawScene({ path, objects: IN_FLIGHT.objects });
      const scene = sceneElement(root);
      expect(scene.querySelector('[data-scene-object="path"], .scene-path')).toBeNull();
      // The plane paints no ground of its own, and nothing inside it is a strip under the objects.
      const ground = plane(root);
      expect(getComputedStyle(ground as HTMLElement).backgroundColor).toBe("rgba(0, 0, 0, 0)");
      expect(getComputedStyle(ground as HTMLElement).backgroundImage).toBe("none");
      for (const child of ground?.children ?? []) {
        expect(["stone", "gate", "post"]).toContain(child.getAttribute("data-scene-object"));
      }
      document.body.replaceChildren();
    }
  });

  it("no_scene_draws_a_cloud", () => {
    for (const scene of [IN_FLIGHT, sceneOf()]) {
      const { root } = drawScene(scene);
      expect(
        sceneElement(root).querySelector('[data-scene-object="cloud"], .scene-cloud'),
      ).toBeNull();
      expect(sceneElement(root).querySelector('[data-motion="drift"]')).toBeNull();
      document.body.replaceChildren();
    }
  });

  it("the_sun_rays_and_ring_are_drawn_only_while_the_scene_holds_an_object", () => {
    const { root, renderer } = drawScene(sceneOf());
    expect(drawnGroup(root)).toEqual([]);
    renderer.draw({ ...projectViewOf({ scene: sceneOf({ gates: ["Walk it"] }) }), revision: 2 });
    expect(drawnGroup(root)).toEqual([...SUN_GROUP, "plane"]);
    renderer.draw({ ...projectViewOf({ scene: sceneOf() }), revision: 3 });
    // Taken out of the page, not hidden, so no endless motion runs on what is not drawn.
    expect(drawnGroup(root)).toEqual([]);
    expect(
      sceneElement(root).querySelector(
        "[data-motion='sweep'], [data-motion='spin'], [data-motion='swell']",
      ),
    ).toBeNull();
  });

  it("the_scene_draws_rays_ring_sun_water_horizon_then_the_plane_from_back_to_front", () => {
    const scene = sceneElement(drawScene(IN_FLIGHT).root);
    expect(
      [...scene.children].map((element) => element.getAttribute("data-scene-object") ?? "plane"),
    ).toEqual(["sky", "rays", "ring", "sun", "water", "horizon", "plane"]);
  });

  it("an_empty_scene_holds_no_stone_gate_or_post", () => {
    const { root } = drawScene(sceneOf());
    expect(objects(root)).toEqual([]);
    expect(
      [...sceneElement(root).querySelectorAll<HTMLElement>("[data-scene-object]")].map(
        (element) => element.dataset["sceneObject"],
      ),
    ).toEqual([...FIXED]);
  });

  it("a_newer_view_updates_the_objects_in_place_by_key", () => {
    const { root, renderer } = drawScene(IN_FLIGHT);
    const fixed = FIXED.map((kind) => one(root, kind));
    const [plan, , gate, post] = objects(root);
    const next = sceneOf({ stones: ["build"], gates: ["Walk it", "Lantern bridge"] });
    renderer.draw({ ...projectViewOf({ scene: next }), revision: 2 });
    const after = objects(root);
    expect(described(root)).toEqual([
      ["stone", "build"],
      ["gate", "Walk it"],
      ["gate", "Lantern bridge"],
    ]);
    // `stone-0` and `gate-0` are kept keys, so their nodes stay; the post's key is gone.
    expect(after[0]).toBe(plan);
    expect(after[1]).toBe(gate);
    expect(post?.isConnected).toBe(false);
    FIXED.forEach((kind, index) => expect(one(root, kind)).toBe(fixed[index]));

    const drawn = sceneElement(root).innerHTML;
    renderer.draw({ ...projectViewOf({ scene: next }), revision: 3 });
    expect(sceneElement(root).innerHTML).toBe(drawn);
    objects(root).forEach((element, index) => expect(element).toBe(after[index]));
  });

  it("the_scene_is_hidden_from_assistive_technology_and_holds_nothing_focusable", () => {
    const scene = sceneElement(drawScene(IN_FLIGHT).root);
    expect(scene.getAttribute("aria-hidden")).toBe("true");
    expect(scene.hasAttribute("inert")).toBe(true);
    for (const element of [scene, ...scene.querySelectorAll<HTMLElement>("*")]) {
      expect(element.matches("button, a, input, select, textarea, [tabindex]")).toBe(false);
    }
  });

  it("the_scenes_words_are_each_gates_name_on_its_plate_and_each_stones_words_on_its_stone", () => {
    const { root } = drawScene(
      sceneOf({
        stones: ["plan", "spec-review"],
        stoneWords: ["Plan", "Spec Review"],
        gates: ["Walk it", "Lantern bridge"],
        posts: ["Far"],
      }),
    );
    const scene = sceneElement(root);
    const words = document.createTreeWalker(scene, NodeFilter.SHOW_TEXT);
    for (let node = words.nextNode(); node !== null; node = words.nextNode()) {
      const on = node.parentElement;
      const held = on?.closest('[data-scene-object="plate"], .scene-stone-words');
      expect(held, node.textContent ?? "").not.toBeNull();
    }
    expect(plates(root).map((plate) => plate.textContent)).toEqual(["Walk it", "Lantern bridge"]);
    expect(plates(root).map((plate) => plate.dataset["sceneFor"])).toEqual([
      "Walk it",
      "Lantern bridge",
    ]);
    expect(stoneWords(root).map((element) => element.textContent)).toEqual(["Plan", "Spec Review"]);
  });

  it("each_stone_holds_its_words_whole_as_its_text", () => {
    const { root } = drawScene(
      sceneOf({
        stones: ["implementation", "code-integrity"],
        stoneWords: ["Implementation", "Code Integrity"],
      }),
    );
    const stones = objects(root);
    expect(stones).toHaveLength(2);
    for (const [index, stone] of stones.entries()) {
      const held = stone.querySelectorAll(".scene-stone-words");
      expect(held).toHaveLength(1);
      expect(held[0]?.parentElement).toBe(stone);
      expect(held[0]?.textContent).toBe(["Implementation", "Code Integrity"][index]);
    }
    expect(stones.map((stone) => stone.dataset["sceneFor"])).toEqual([
      "implementation",
      "code-integrity",
    ]);
  });

  it("two_stones_of_one_step_each_carry_their_own_words", () => {
    const { root } = drawScene(
      sceneOf({ stones: ["audit", "audit"], stoneWords: ["Design Audit", "Plan Audit"] }),
    );
    expect(stoneWords(root).map((element) => element.textContent)).toEqual([
      "Design Audit",
      "Plan Audit",
    ]);
  });

  it("words_holding_markup_are_plain_text_and_add_no_element", () => {
    const markup = "<img src=x onerror=alert(1)>";
    const { root } = drawScene(sceneOf({ stones: ["plan"], stoneWords: [markup] }));
    expect(root.querySelector("img")).toBeNull();
    expect(stoneWords(root).map((element) => element.textContent)).toEqual([markup]);
  });

  it("a_running_stone_turned_done_keeps_its_words_element", () => {
    const { root, renderer } = drawScene(running(sceneOf({ stones: ["plan"] }), "plan"));
    const [before] = stoneWords(root);
    renderer.draw({ ...projectViewOf({ scene: DONE_PLAN }), revision: 2 });
    expect(stoneWords(root)).toEqual([before]);
    expect(before?.textContent).toBe("plan");
  });

  it("a_kept_stone_takes_its_new_words", () => {
    const first = sceneOf({ stones: ["audit"], stoneWords: ["Design Audit"] });
    const { root, renderer } = drawScene(first);
    const [before] = stoneWords(root);
    const next = sceneOf({ stones: ["audit"], stoneWords: ["Audit"] });
    renderer.draw({ ...projectViewOf({ scene: next }), revision: 2 });
    expect(stoneWords(root)).toEqual([before]);
    expect(before?.textContent).toBe("Audit");
  });

  it("a_leaving_stone_takes_its_words_with_it", () => {
    const { root, renderer } = drawScene(sceneOf({ stones: ["plan", "review"] }));
    const [, leaving] = stoneWords(root);
    renderer.draw({ ...projectViewOf({ scene: sceneOf({ stones: ["plan"] }) }), revision: 2 });
    expect(leaving?.isConnected).toBe(false);
    expect(stoneWords(root).map((element) => element.textContent)).toEqual(["plan"]);
  });

  it("a_stone_given_no_words_draws_no_words_element", () => {
    const bare: Scene = {
      path: true,
      objects: [{ key: "stone-0", kind: "stone", name: "plan" }],
    };
    const { root } = drawScene(bare);
    expect(objects(root)).toHaveLength(1);
    expect(stoneWords(root)).toEqual([]);
  });

  it("the_words_carry_no_scene_object_and_no_scene_for_mark", () => {
    const { root } = drawScene(
      sceneOf({ stones: ["plan", "review"], gates: ["Walk it"], posts: ["Far"] }),
    );
    expect(objects(root)).toHaveLength(4);
    for (const element of stoneWords(root)) {
      expect(element.hasAttribute("data-scene-object")).toBe(false);
      expect(element.hasAttribute("data-scene-for")).toBe(false);
    }
  });

  it("a_station_name_holding_markup_adds_no_element", () => {
    const name = "<img src=x onerror=alert(1)>";
    const { root } = drawScene(sceneOf({ gates: [name] }));
    expect(root.querySelector("img")).toBeNull();
    expect(objects(root).map((element) => element.dataset["sceneFor"])).toEqual([name]);
    expect(plates(root).map((plate) => plate.textContent)).toEqual([name]);
  });

  it("a_kept_gate_takes_its_new_name_on_its_plate", () => {
    const { root, renderer } = drawScene(sceneOf({ gates: ["Walk it"] }));
    const [plate] = plates(root);
    renderer.draw({ ...projectViewOf({ scene: sceneOf({ gates: ["Walked it"] }) }), revision: 2 });
    expect(plates(root)).toEqual([plate]);
    expect(plate?.textContent).toBe("Walked it");
    expect(plate?.dataset["sceneFor"]).toBe("Walked it");
  });

  it("an_object_keeps_its_box_when_objects_of_another_kind_appear", async () => {
    await page.viewport(1440, 900);
    const { root, renderer } = drawScene(sceneOf({ gates: ["Walk it"], posts: ["Far"] }));
    const before = [boxOf(root, "gate", "Walk it"), boxOf(root, "post", "Far")];
    renderer.draw({
      ...projectViewOf({
        scene: sceneOf({ stones: ["plan", "review"], gates: ["Walk it"], posts: ["Far"] }),
      }),
      revision: 2,
    });
    expect([boxOf(root, "gate", "Walk it"), boxOf(root, "post", "Far")]).toEqual(before);
  });

  it("the_farthest_post_going_moves_no_other_post", async () => {
    await page.viewport(1440, 900);
    const { root, renderer } = drawScene(sceneOf({ posts: ["P1", "P2", "P3"] }));
    const before = [boxOf(root, "post", "P1"), boxOf(root, "post", "P2")];
    renderer.draw({ ...projectViewOf({ scene: sceneOf({ posts: ["P1", "P2"] }) }), revision: 2 });
    expect([boxOf(root, "post", "P1"), boxOf(root, "post", "P2")]).toEqual(before);
  });
});

function expectDrawnBox(element: Element): void {
  const box = element.getBoundingClientRect();
  expect(box.width, element.className).toBeGreaterThan(0);
  expect(box.height, element.className).toBeGreaterThan(0);
  expect(element.checkVisibility({ opacityProperty: true, visibilityProperty: true })).toBe(true);
}

describe("the scene's look, in a wide window", () => {
  beforeEach(async () => {
    await page.viewport(1440, 900);
  });

  afterEach(async () => {
    await page.viewport(414, 896);
  });

  it("the_scene_spans_the_window_from_the_header_to_its_bottom", () => {
    const { root } = drawScene(IN_FLIGHT);
    const view = root.querySelector(".project-view");
    expect(view?.getBoundingClientRect().bottom).toBeLessThan(window.innerHeight);
    const box = sceneElement(root).getBoundingClientRect();
    const header = root.querySelector(".banner")?.getBoundingClientRect();
    expect(box.left).toBeLessThanOrEqual(0.5);
    expect(box.right).toBeGreaterThanOrEqual(window.innerWidth - 0.5);
    expect(box.top).toBeLessThanOrEqual((header?.bottom ?? 0) + 0.5);
    expect(box.bottom).toBeGreaterThanOrEqual(window.innerHeight - 0.5);
  });

  it("sky_horizon_and_water_each_have_a_drawn_box", () => {
    const { root, renderer } = drawScene(IN_FLIGHT);
    for (const kind of FIXED) expectDrawnBox(one(root, kind));
    for (const element of objects(root)) expectDrawnBox(element);
    renderer.draw({ ...projectViewOf({ scene: sceneOf() }), revision: 2 });
    expect(drawnGroup(root)).toEqual([]);
  });

  it("each_object_stands_strictly_higher_than_the_one_before_it", () => {
    const { root } = drawScene(IN_FLIGHT);
    expect(bottoms(root)).toHaveLength(4);
    expectStrictlyRising(bottoms(root));
    // Every object stands on the water, below the horizon.
    const horizon = one(root, "horizon").getBoundingClientRect().top;
    for (const edge of bottoms(root)) expect(edge).toBeGreaterThan(horizon);
  });

  it("forty_posts_still_rise_strictly", () => {
    const posts = Array.from({ length: 40 }, (_, index) => `Station ${index}`);
    const { root } = drawScene(sceneOf({ posts }));
    expect(bottoms(root)).toHaveLength(40);
    expectStrictlyRising(bottoms(root));
  });

  it("every_drawn_element_of_the_scene_lies_inside_an_object", () => {
    const scene = sceneElement(drawScene(IN_FLIGHT).root);
    const leaves = [...scene.querySelectorAll("*")].filter(
      (element) => element.children.length === 0 && element.checkVisibility(),
    );
    expect(leaves.length).toBeGreaterThan(0);
    for (const leaf of leaves) {
      expect(leaf.closest("[data-scene-object]"), leaf.className).not.toBeNull();
    }
  });

  it("a_click_on_a_scene_object_reaches_no_scene_element_and_changes_nothing", () => {
    const { root } = drawScene(IN_FLIGHT);
    const scene = sceneElement(root);
    for (const object of objects(root)) {
      const box = object.getBoundingClientRect();
      const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
      expect(hit).not.toBeNull();
      expect(scene.contains(hit)).toBe(false);
      const text = document.body.innerText;
      (hit as HTMLElement).click();
      expect(document.body.innerText).toBe(text);
    }
  });

  it("a_lost_line_and_old_marks_move_no_scene_object", () => {
    const { root, renderer } = drawScene(IN_FLIGHT);
    const boxes = () =>
      [...sceneElement(root).querySelectorAll("[data-scene-object]")].map((element) =>
        JSON.stringify(element.getBoundingClientRect()),
      );
    const before = boxes();
    renderer.draw({
      ...projectViewOf({
        scene: IN_FLIGHT,
        old: "Old",
        lost: "The server cannot be reached; last read 3 s ago",
        parts: [
          {
            key: "stands",
            heading: "Where it stands",
            lines: Array.from({ length: 40 }, (_, index) => ({
              key: `s${index}`,
              text: "A line",
              old: "Old: read 12 s ago",
            })),
          },
        ],
      }),
      revision: 2,
    });
    expect(boxes()).toEqual(before);
  });
});

describe("what the scene draws for its motion", () => {
  beforeEach(async () => {
    await page.viewport(1280, 800);
  });

  it("each_gate_carries_lantern_marks_naming_it", () => {
    const { root } = drawScene(sceneOf({ gates: ["Walk it", "Lantern bridge"], posts: ["Far"] }));

    for (const gate of objects(root).filter((e) => e.dataset["sceneObject"] === "gate")) {
      const lanterns = marks(root, "lantern").filter((lantern) => gate.contains(lantern));
      expect(lanterns.length).toBeGreaterThanOrEqual(1);
      for (const lantern of lanterns) {
        expect(lantern.dataset["sceneObject"]).toBe("mark");
        expect(lantern.dataset["sceneFor"]).toBe(gate.dataset["sceneFor"]);
        expectDrawnBox(lantern);
      }
    }
    expect(marks(root, "lantern").every((l) => l.closest('[data-scene-object="gate"]'))).toBe(true);
  });

  it("a_ball_mark_stands_on_each_stone_marked_running_and_on_no_other", () => {
    const { root, renderer } = drawScene(running(IN_FLIGHT, "plan"));
    const [ball, ...others] = marks(root, "ball");
    expect(others).toEqual([]);
    expect(ball?.dataset["sceneObject"]).toBe("mark");
    expect(ball?.dataset["sceneFor"]).toBe("plan");
    expect(ball?.parentElement).toBe(objects(root)[0]);
    expectDrawnBox(ball as HTMLElement);

    renderer.draw({ ...projectViewOf({ scene: IN_FLIGHT }), revision: 2 });

    expect(marks(root, "ball")).toEqual([]);
  });

  it("two_running_stones_carry_two_balls", () => {
    const { root } = drawScene(running(IN_FLIGHT, "plan", "review"));

    expect(marks(root, "ball").map((ball) => ball.dataset["sceneFor"])).toEqual(["plan", "review"]);
  });

  it("sun_rays_ring_and_marks_hold_nothing_focusable_and_a_press_on_a_ball_reaches_what_is_in_front", () => {
    const { root } = drawScene(running(IN_FLIGHT, "plan"));
    const scene = sceneElement(root);
    const group = SUN_GROUP.map((kind) => one(root, kind));
    const drawn = [...group, ...marks(root, "ball"), ...marks(root, "lantern")];
    for (const element of drawn) {
      expect(element.querySelector("a, button, input, [tabindex]")).toBeNull();
      expect(element.getAttribute("tabindex")).toBeNull();
    }
    const box = (marks(root, "ball")[0] as HTMLElement).getBoundingClientRect();
    const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    expect(hit).not.toBeNull();
    expect(scene.contains(hit)).toBe(false);
  });

  it("each_moving_element_sits_inside_its_scene_object_and_carries_its_motion_mark", () => {
    const { root } = drawScene(running(IN_FLIGHT, "plan"));
    expect(sceneElement(root).dataset["motion"]).toBe("turn");
    const expected = [
      [one(root, "water"), "travel"],
      [one(root, "sun"), "swell"],
      [one(root, "rays"), "sweep"],
      [one(root, "ring"), "spin"],
      ...marks(root, "ball").map((ball) => [ball, "hop"] as const),
      ...marks(root, "lantern").map((lantern) => [lantern, "swing"] as const),
    ] as const;
    for (const [object, motion] of expected) {
      const holder = object as HTMLElement;
      expect(holder.dataset["motion"]).toBeUndefined();
      const moving = holder.querySelector<HTMLElement>(`[data-motion="${motion as string}"]`);
      expect(moving, motion as string).not.toBeNull();
      expectDrawnBox(moving as HTMLElement);
    }
  });
});

/** A motion that only records the movements the scene hands it. */
function recordingMotion() {
  const move = vi.fn<Motion["move"]>();
  const motion = {
    togglePaused: () => undefined,
    setReduced: () => undefined,
    onState: () => undefined,
    attachScene: () => undefined,
    enter: () => undefined,
    rise: () => undefined,
    move,
  } satisfies Motion;
  return { motion, move };
}

/** The in-flight scene with the given objects carrying a movement key. */
function movingScene(moves: Readonly<Record<string, string>>): Scene {
  return {
    ...IN_FLIGHT,
    objects: IN_FLIGHT.objects.map((object) => {
      const key = moves[object.key];
      return key === undefined ? object : { ...object, moves: key };
    }),
  };
}

describe("the scene hands a moving stone to motion", () => {
  it("a_newer_scene_with_a_moving_stone_hands_its_element_and_key_to_move_once_after_it_is_in_the_page", () => {
    const { motion, move } = recordingMotion();
    const control = createScene(document, IN_FLIGHT, motion);
    const place = control.element.querySelector(".scene-plane");
    const inPage: boolean[] = [];
    move.mockImplementation((object) => inPage.push(place?.contains(object) === true));

    control.update(movingScene({ "stone-1": "mark-3" }));

    expect(move).toHaveBeenCalledTimes(1);
    const [object, key] = move.mock.calls[0] ?? [];
    expect(key).toBe("mark-3");
    expect((object as HTMLElement).dataset["sceneFor"]).toBe("review");
    expect(inPage).toEqual([true]);

    control.update(IN_FLIGHT);
    expect(move).toHaveBeenCalledTimes(1);
  });

  it("the_first_drawing_hands_nothing", () => {
    const { motion, move } = recordingMotion();

    createScene(document, movingScene({ "stone-0": "mark-1" }), motion);

    expect(move).not.toHaveBeenCalled();
  });

  it("a_gate_or_post_is_never_handed_to_move", () => {
    const { motion, move } = recordingMotion();
    const control = createScene(document, IN_FLIGHT, motion);

    control.update(movingScene({ "gate-0": "mark-1", "post-0": "mark-2" }));

    expect(move).not.toHaveBeenCalled();
  });

  it("a_stone_that_leaves_is_removed_at_once_with_no_movement", () => {
    const { motion, move } = recordingMotion();
    const control = createScene(document, IN_FLIGHT, motion);
    const leaving = control.element.querySelector('[data-scene-for="review"]');
    expect(leaving).not.toBeNull();
    expect(control.element.contains(leaving)).toBe(true);

    control.update({
      ...IN_FLIGHT,
      objects: IN_FLIGHT.objects.filter((object) => object.name !== "review"),
    });

    expect(control.element.contains(leaving)).toBe(false);
    expect(control.element.querySelector('[data-scene-for="review"]')).toBeNull();
    expect(move).not.toHaveBeenCalled();
  });
});

describe("the scene draws a done stone", () => {
  it("a_stone_the_view_marks_done_carries_the_done_class_and_no_ball", () => {
    const { root, renderer } = drawScene(DONE_THEN_RUNNING);

    const [done, ...running] = objects(root);
    expect(done?.dataset["sceneFor"]).toBe("plan");
    expect(done?.classList.contains("scene-stone-done")).toBe(true);
    expect(done?.classList.contains("scene-stone-running")).toBe(false);
    expect(done?.querySelector('[data-scene-mark="ball"]')).toBeNull();
    expect(running.every((stone) => !stone.classList.contains("scene-stone-done"))).toBe(true);
    expect(marks(root, "ball")).toHaveLength(2);

    renderer.draw({ ...projectViewOf({ scene: IN_FLIGHT }), revision: 2 });

    expect(objects(root)[0]?.classList.contains("scene-stone-done")).toBe(false);
  });

  it("stones_the_view_gives_as_done_running_running_stand_at_their_places_in_that_order", () => {
    const { motion } = recordingMotion();
    const placed = (scene: Scene) => {
      const control = createScene(document, scene, motion);
      return [...control.element.querySelectorAll<HTMLElement>('[data-scene-object="stone"]')].map(
        (stone) => [
          stone.dataset["sceneFor"],
          stone.style.getPropertyValue("--scene-x"),
          stone.style.getPropertyValue("--scene-y"),
        ],
      );
    };

    const kept = placed(DONE_THEN_RUNNING);

    expect(kept.map(([name]) => name)).toEqual(["plan", "build", "review"]);
    const allRunning = placed(sceneOf({ stones: ["plan", "build", "review"] }));
    expect(kept).toEqual(allRunning);
  });

  it("a_done_stone_the_view_gives_no_moves_is_never_handed_to_motion", () => {
    const { motion, move } = recordingMotion();
    const control = createScene(document, DONE_THEN_RUNNING, motion);

    control.update({ ...DONE_THEN_RUNNING, objects: [...DONE_THEN_RUNNING.objects] });
    expect(move).not.toHaveBeenCalled();

    control.update({
      ...DONE_THEN_RUNNING,
      objects: DONE_THEN_RUNNING.objects.map((object) =>
        object.key === "stone-2" ? { ...object, moves: "mark-4" } : object,
      ),
    });

    expect(move).toHaveBeenCalledTimes(1);
    const [handed] = move.mock.calls[0] ?? [];
    expect((handed as HTMLElement).dataset["sceneFor"]).toBe("review");
  });
});
