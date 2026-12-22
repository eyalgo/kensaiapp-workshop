import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import type { Scene } from "../../src/bridge";
import { FIRST_USE, projectViewOf, rowOf, sceneOf, viewOf } from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";

/** The scene of a change in flight: two steps, the open station and a station still ahead. */
const IN_FLIGHT = sceneOf({
  stones: ["plan", "review"],
  gates: ["Walk it"],
  posts: ["Harbour gate"],
});

const FIXED = ["sky", "horizon", "water", "path"] as const;

afterEach(() => document.body.replaceChildren());

/** The project view on screen with the given scene. */
function drawScene(scene: Scene) {
  const mounted = mountRenderer();
  mounted.renderer.draw(projectViewOf({ scene }));
  return mounted;
}

function sceneElement(root: HTMLElement): HTMLElement {
  const found = root.querySelectorAll<HTMLElement>("[data-scene]");
  expect(found).toHaveLength(1);
  return found[0] as HTMLElement;
}

function one(root: HTMLElement, kind: string): HTMLElement {
  const found = root.querySelectorAll<HTMLElement>(`[data-scene-object="${kind}"]`);
  expect(found, kind).toHaveLength(1);
  return found[0] as HTMLElement;
}

/** The stones, gates and posts, in page order. */
function objects(root: HTMLElement): HTMLElement[] {
  const kinds = ["stone", "gate", "post"].map((kind) => `[data-scene-object="${kind}"]`);
  return [...root.querySelectorAll<HTMLElement>(`[data-scene] :is(${kinds.join(",")})`)];
}

function clouds(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>('[data-scene] [data-scene-object="cloud"]')];
}

function marks(root: HTMLElement, mark: "ball" | "lantern"): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(`[data-scene] [data-scene-mark="${mark}"]`)];
}

/** The scene with the named stones marked as running. */
function running(scene: Scene, ...names: string[]): Scene {
  const objects = scene.objects.map((object) =>
    names.includes(object.name) ? { ...object, running: true } : object,
  );
  return { ...scene, objects };
}

function described(root: HTMLElement) {
  return objects(root).map((element) => [
    element.dataset["sceneObject"],
    element.dataset["sceneFor"],
    element.style.getPropertyValue("--scene-place"),
    element.style.getPropertyValue("--scene-count"),
  ]);
}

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

  it("the_objects_come_in_the_given_order_with_their_kind_name_place_and_count", () => {
    expect(described(drawScene(IN_FLIGHT).root)).toEqual([
      ["stone", "plan", "0", "4"],
      ["stone", "review", "1", "4"],
      ["gate", "Walk it", "2", "4"],
      ["post", "Harbour gate", "3", "4"],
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

  it("the_path_element_is_hidden_unless_the_view_says_there_is_a_path", () => {
    const { root, renderer } = drawScene({ path: false, objects: IN_FLIGHT.objects });
    expect(one(root, "path").hidden).toBe(true);
    renderer.draw({ ...projectViewOf({ scene: IN_FLIGHT }), revision: 2 });
    expect(one(root, "path").hidden).toBe(false);
    renderer.draw({ ...projectViewOf({ scene: sceneOf() }), revision: 3 });
    expect(one(root, "path").hidden).toBe(true);
  });

  it("an_empty_scene_holds_no_stone_gate_or_post", () => {
    const { root } = drawScene(sceneOf());
    expect(objects(root)).toEqual([]);
    expect(
      [...sceneElement(root).querySelectorAll<HTMLElement>("[data-scene-object]")]
        .map((element) => element.dataset["sceneObject"])
        .filter((kind) => kind !== "cloud"),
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
      ["stone", "build", "0", "3"],
      ["gate", "Walk it", "1", "3"],
      ["gate", "Lantern bridge", "2", "3"],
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

  it("the_scene_shows_no_text", () => {
    const scene = sceneElement(drawScene(IN_FLIGHT).root);
    expect(scene.textContent).toBe("");
  });

  it("a_station_name_holding_markup_adds_no_element", () => {
    const name = "<img src=x onerror=alert(1)>";
    const { root } = drawScene(sceneOf({ gates: [name] }));
    expect(root.querySelector("img")).toBeNull();
    expect(objects(root).map((element) => element.dataset["sceneFor"])).toEqual([name]);
  });
});

/** The stones, gates and posts' bottom edges, in the order the scene lists them. */
function bottoms(root: HTMLElement): number[] {
  return objects(root).map((element) => element.getBoundingClientRect().bottom);
}

function expectDrawnBox(element: Element): void {
  const box = element.getBoundingClientRect();
  expect(box.width, element.className).toBeGreaterThan(0);
  expect(box.height, element.className).toBeGreaterThan(0);
  expect(element.checkVisibility({ opacityProperty: true, visibilityProperty: true })).toBe(true);
}

function expectStrictlyRising(edges: readonly number[]): void {
  edges.slice(1).forEach((edge, index) => expect(edge).toBeLessThan(edges[index] as number));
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
    expect(one(root, "path").checkVisibility()).toBe(false);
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

  it("every_scene_draws_at_least_one_cloud_wholly_above_the_horizon_with_no_reading_too", () => {
    for (const scene of [IN_FLIGHT, sceneOf()]) {
      const { root } = drawScene(scene);
      const horizon = one(root, "horizon").getBoundingClientRect().top;
      expect(clouds(root).length).toBeGreaterThanOrEqual(2);
      for (const cloud of clouds(root)) {
        expectDrawnBox(cloud);
        for (const element of [cloud, ...cloud.querySelectorAll("*")]) {
          expect(element.getBoundingClientRect().bottom).toBeLessThan(horizon);
        }
        expect(cloud.textContent).toBe("");
      }
      document.body.replaceChildren();
    }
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

  it("clouds_and_marks_hold_nothing_focusable_and_a_press_on_a_ball_reaches_what_is_in_front", () => {
    const { root } = drawScene(running(IN_FLIGHT, "plan"));
    const scene = sceneElement(root);
    const drawn = [...clouds(root), ...marks(root, "ball"), ...marks(root, "lantern")];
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
      ...clouds(root).map((cloud) => [cloud, "drift"] as const),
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
