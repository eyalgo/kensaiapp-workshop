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

const FIXED = ["sky", "water", "horizon"] as const;
const SUN_GROUP = ["rays", "ring", "sun"] as const;

// DESIGN.md's colours, as the browser reports them.
const INK = "rgb(21, 23, 26)";
const PAPER = "rgb(251, 251, 246)";
const FINISH = "rgb(255, 200, 61)";
const PRIMARY = "rgb(31, 63, 209)";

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

function plane(root: HTMLElement): HTMLElement | null {
  return root.querySelector<HTMLElement>("[data-scene] > .scene-plane");
}

/** The object of the given kind in the scene, with its one moving element when it has one. */
function shape(root: HTMLElement, kind: string): HTMLElement {
  const found = one(root, kind).querySelector<HTMLElement>("[data-motion]");
  expect(found, kind).not.toBeNull();
  return found as HTMLElement;
}

/** Which of the sun, its rays and its ring, and the plane, the scene draws. */
function drawnGroup(root: HTMLElement): string[] {
  const scene = sceneElement(root);
  const kinds = SUN_GROUP.filter((kind) => scene.querySelector(`[data-scene-object="${kind}"]`));
  return plane(root) === null ? [...kinds] : [...kinds, "plane"];
}

function plates(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>('[data-scene] [data-scene-object="plate"]')];
}

/** The same object's box in the view `before` and the view `after`, by kind and name. */
function boxOf(root: HTMLElement, kind: string, name: string): string {
  const found = objects(root).find(
    (element) => element.dataset["sceneObject"] === kind && element.dataset["sceneFor"] === name,
  );
  expect(found, `${kind} ${name}`).toBeDefined();
  return JSON.stringify((found as HTMLElement).getBoundingClientRect());
}

type Box = { left: number; right: number; top: number; bottom: number };

function apart(a: Box, b: Box): boolean {
  return a.right <= b.left || a.left >= b.right || a.bottom <= b.top || a.top >= b.bottom;
}

/** What the scene must stay clear of: every part of the project view, which holds the trail band, and the header. */
function readingBoxes(root: HTMLElement): Box[] {
  const found = [...root.querySelectorAll<HTMLElement>("[data-part], .banner")];
  expect(found.length).toBeGreaterThan(0);
  return found.map((element) => element.getBoundingClientRect());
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

  it("the_scenes_only_text_is_each_gates_name_on_its_plate", () => {
    const { root } = drawScene(
      sceneOf({ stones: ["plan"], gates: ["Walk it", "Lantern bridge"], posts: ["Far"] }),
    );
    const scene = sceneElement(root);
    const words = document.createTreeWalker(scene, NodeFilter.SHOW_TEXT);
    for (let node = words.nextNode(); node !== null; node = words.nextNode()) {
      expect(
        node.parentElement?.closest('[data-scene-object="plate"]'),
        node.textContent ?? "",
      ).not.toBeNull();
    }
    expect(plates(root).map((plate) => plate.textContent)).toEqual(["Walk it", "Lantern bridge"]);
    expect(plates(root).map((plate) => plate.dataset["sceneFor"])).toEqual([
      "Walk it",
      "Lantern bridge",
    ]);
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

describe("the scene's drawing of the approved reference", () => {
  beforeEach(async () => {
    await page.viewport(1440, 900);
  });

  afterEach(async () => {
    await page.viewport(414, 896);
  });

  const withGate = () => drawScene(sceneOf({ gates: ["Walk it"] })).root;

  it("the_sun_is_a_finish_disc_with_a_2px_ink_outline_centred_on_the_horizon", () => {
    const root = withGate();
    const sun = getComputedStyle(shape(root, "sun"));
    expect(sun.backgroundColor).toBe(FINISH);
    expect([sun.borderTopWidth, sun.borderTopStyle, sun.borderTopColor]).toEqual([
      "2px",
      "solid",
      INK,
    ]);
    expect(sun.borderTopLeftRadius).toBe("50%");
    const disc = one(root, "sun").getBoundingClientRect();
    const horizon = one(root, "horizon").getBoundingClientRect();
    expect((disc.top + disc.bottom) / 2).toBeCloseTo((horizon.top + horizon.bottom) / 2, 0);
    expect((disc.left + disc.right) / 2).toBeCloseTo(window.innerWidth / 2, 0);
    expect(one(root, "sun").textContent).toBe("");
  });

  it("the_ring_is_a_dashed_ink_circle_larger_than_the_sun", () => {
    const root = withGate();
    const ring = getComputedStyle(shape(root, "ring"));
    expect([ring.borderTopWidth, ring.borderTopStyle, ring.borderTopColor]).toEqual([
      "3px",
      "dashed",
      INK,
    ]);
    expect(ring.borderTopLeftRadius).toBe("50%");
    expect(one(root, "ring").offsetWidth).toBeGreaterThan(one(root, "sun").offsetWidth);
    expect(one(root, "ring").textContent).toBe("");
  });

  it("the_rays_are_a_hard_edged_repeating_pattern_of_one_colour", () => {
    const root = withGate();
    const rays = getComputedStyle(shape(root, "rays"));
    expect(getComputedStyle(document.documentElement).getPropertyValue("--rays").trim()).toBe(
      "rgba(236, 118, 34, 0.74)",
    );
    expect(rays.backgroundImage).toContain("repeating-conic-gradient");
    expect(rays.backgroundImage).toContain("rgba(236, 118, 34, 0.74)");
    expect(rays.backgroundImage).not.toContain("radial");
    // Each stop starts where the one before ends, so no colour is blended.
    const stops = [...rays.backgroundImage.matchAll(/([\d.]+)deg/g)].map((stop) => Number(stop[1]));
    expect(stops).toEqual([0, 4.5, 4.5, 10]);
    const box = one(root, "rays").offsetWidth;
    expect(box).toBeGreaterThanOrEqual(2600);
    expect(box).toBeGreaterThanOrEqual(1.5 * Math.max(window.innerWidth, window.innerHeight));
    expect(one(root, "rays").textContent).toBe("");
  });

  it("each_gate_carries_one_plate_with_its_name_between_its_legs_below_its_lanterns", () => {
    const root = drawScene(sceneOf({ gates: ["Walk it", "Lantern bridge"] })).root;
    const gates = objects(root).filter((element) => element.dataset["sceneObject"] === "gate");
    expect(gates).toHaveLength(2);
    for (const gate of gates) {
      const own = plates(root).filter((plate) => gate.contains(plate));
      expect(own).toHaveLength(1);
      const plate = own[0] as HTMLElement;
      expect(plate.textContent).toBe(gate.dataset["sceneFor"]);
      const [left, right] = [...gate.querySelectorAll(".scene-gate-leg")].map((leg) =>
        leg.getBoundingClientRect(),
      );
      const box = plate.getBoundingClientRect();
      expect(box.left).toBeGreaterThanOrEqual((left?.right ?? 0) - 6);
      expect(box.right).toBeLessThanOrEqual((right?.left ?? 0) + 6);
      for (const lantern of marks(root, "lantern").filter((mark) => gate.contains(mark))) {
        expect(box.top).toBeGreaterThan(lantern.getBoundingClientRect().bottom);
      }
      const style = getComputedStyle(plate);
      expect(style.backgroundColor).toBe(PAPER);
      expect(style.color).toBe(INK);
      expect([style.borderTopWidth, style.borderTopStyle, style.borderTopColor]).toEqual([
        "2px",
        "solid",
        INK,
      ]);
      expect(style.boxShadow).toBe(`${INK} 4px 4px 0px 0px`);
      expect(style.borderTopLeftRadius).toBe("8px");
      expect(style.fontFamily.startsWith('"Space Grotesk"')).toBe(true);
      expect(style.fontFamily.endsWith("system-ui, sans-serif")).toBe(true);
    }
  });

  it("the_beam_spans_both_legs_and_a_lantern_hangs_below_it_toward_each_leg", () => {
    const [gate] = objects(withGate()) as [HTMLElement];
    const [left, right] = [...gate.querySelectorAll<HTMLElement>(".scene-gate-leg")];
    const beam = gate.querySelector<HTMLElement>(".scene-gate-beam") as HTMLElement;
    expect(beam.offsetLeft).toBeLessThanOrEqual(left?.offsetLeft ?? -1);
    expect(beam.offsetLeft + beam.offsetWidth).toBeGreaterThanOrEqual(
      (right?.offsetLeft ?? 0) + (right?.offsetWidth ?? Infinity),
    );
    const middles = marks(gate, "lantern").map((lantern) => {
      expect(lantern.offsetTop).toBeGreaterThanOrEqual(beam.offsetTop + beam.offsetHeight);
      return lantern.offsetLeft + lantern.offsetWidth / 2 < gate.clientWidth / 2;
    });
    expect(middles).toEqual([true, false]);
  });

  it("no_plate_and_not_the_horizon_moves_with_a_lantern_or_the_sun", () => {
    const root = drawScene(IN_FLIGHT).root;
    for (const still of [...plates(root), one(root, "horizon")]) {
      // The one motion over each is the scene's own pointer turn (CP-551, CP-558).
      expect(still.parentElement?.closest("[data-motion]")).toBe(sceneElement(root));
      expect(still.querySelector("[data-motion]")).toBeNull();
    }
  });

  it("a_long_name_wraps_whole_at_the_same_text_size", () => {
    const name = "A very long station name ".repeat(11).slice(0, 255);
    expect(name).toHaveLength(255);
    const short = getComputedStyle(
      plates(drawScene(sceneOf({ gates: ["Walk it"] })).root)[0] as HTMLElement,
    );
    const shortSize = short.fontSize;
    document.body.replaceChildren();

    const plate = plates(drawScene(sceneOf({ gates: [name] })).root)[0] as HTMLElement;
    const style = getComputedStyle(plate);

    expect(plate.textContent).toBe(name);
    expect(style.fontSize).toBe(shortSize);
    expect(style.whiteSpace).toBe("normal");
    expect(style.textOverflow).toBe("clip");
    expect(style.overflow).toBe("visible");
    expect(plate.scrollHeight).toBeLessThanOrEqual(plate.clientHeight + 1);
    expect(plate.offsetHeight).toBeGreaterThan(2 * parseFloat(shortSize));
  });

  it("the_gate_has_ink_legs_a_blue_beam_and_yellow_lanterns_with_3px_ink_outlines", () => {
    const root = withGate();
    const [gate] = objects(root);
    const part = (selector: string) =>
      [...(gate?.querySelectorAll(selector) ?? [])].map((element) => getComputedStyle(element));
    expect(part(".scene-gate-leg")).toHaveLength(2);
    for (const leg of part(".scene-gate-leg")) expect(leg.backgroundColor).toBe(INK);
    expect(part(".scene-gate-bar")).toHaveLength(1);
    expect(part(".scene-gate-bar")[0]?.backgroundColor).toBe(INK);
    const [beam] = part(".scene-gate-beam");
    expect(beam?.backgroundColor).toBe(PRIMARY);
    expect([beam?.borderTopWidth, beam?.borderTopColor]).toEqual(["3px", INK]);
    const lanterns = marks(root, "lantern").map((lantern) =>
      getComputedStyle(lantern.querySelector("[data-motion]") as Element),
    );
    expect(lanterns).toHaveLength(2);
    for (const lantern of lanterns) {
      expect(lantern.backgroundColor).toBe(FINISH);
      expect([lantern.borderTopWidth, lantern.borderTopStyle, lantern.borderTopColor]).toEqual([
        "3px",
        "solid",
        INK,
      ]);
    }
  });

  it("a_running_stone_is_light_with_an_ink_ring_and_another_stone_is_ink", () => {
    const root = drawScene(running(sceneOf({ stones: ["plan", "review"] }), "plan")).root;
    const [lit, dark] = objects(root).map((stone) => getComputedStyle(stone));
    expect(lit?.backgroundColor).toBe(PAPER);
    expect(lit?.boxShadow.startsWith(`${INK} 0px 0px 0px 4px`)).toBe(true);
    expect(lit?.boxShadow).toContain("rgb(127, 179, 157) 0px 16px 0px -2px");
    expect(dark?.backgroundColor).toBe(INK);
    expect(dark?.boxShadow).toBe("rgb(127, 179, 157) 0px 16px 0px -2px");
    expect(lit?.backgroundColor).not.toBe(dark?.backgroundColor);
    expect(objects(root).map((stone) => stone.classList.contains("scene-stone-running"))).toEqual([
      true,
      false,
    ]);
  });

  it("the_ball_is_blue_with_a_3px_ink_outline", () => {
    const root = drawScene(running(sceneOf({ stones: ["plan"] }), "plan")).root;
    const ball = getComputedStyle(
      marks(root, "ball")[0]?.querySelector("[data-motion]") as Element,
    );
    expect(ball.backgroundColor).toBe(PRIMARY);
    expect([ball.borderTopWidth, ball.borderTopStyle, ball.borderTopColor]).toEqual([
      "3px",
      "solid",
      INK,
    ]);
  });

  it("the_ball_stands_upright_with_its_foot_30px_farther_than_its_stones_centre", () => {
    const root = drawScene(running(sceneOf({ stones: ["plan"] }), "plan")).root;
    const [stone] = objects(root) as [HTMLElement];
    const [ball] = marks(root, "ball") as [HTMLElement];
    // On the plane before its tilt, where farther is up (design § 4, the reference's running ball).
    expect(ball.offsetParent).toBe(stone);
    expect(ball.offsetTop + ball.offsetHeight).toBe(stone.clientHeight / 2 - 30);
    expect(ball.offsetLeft + ball.offsetWidth / 2).toBe(stone.clientWidth / 2);
    const matrix = new DOMMatrix(getComputedStyle(ball).transform);
    expect(Math.atan2(matrix.m23, matrix.m22) * (180 / Math.PI)).toBeCloseTo(-64, 0);
  });

  it("the_post_and_its_cap_have_the_reference_sizes", () => {
    const [post] = objects(drawScene(sceneOf({ posts: ["Far"] })).root);
    const cap = post?.querySelector<HTMLElement>(".scene-post-cap");
    expect([post?.offsetWidth, post?.offsetHeight]).toEqual([7, 74]);
    expect([cap?.offsetWidth, cap?.offsetHeight]).toEqual([25, 28]);
    expect(getComputedStyle(post as HTMLElement).borderTopLeftRadius).toBe("0px");
    expect(getComputedStyle(post as HTMLElement).backgroundColor).toBe(INK);
    expect(getComputedStyle(cap as HTMLElement).backgroundColor).toBe(PAPER);
    const [body, top] = [post, cap].map((element) => element?.getBoundingClientRect());
    expect(((top?.left ?? 0) + (top?.right ?? 0)) / 2).toBeCloseTo(
      ((body?.left ?? 0) + (body?.right ?? 0)) / 2,
      0,
    );
  });

  it("stones_gates_and_posts_lie_inside_one_plane_tilted_64_degrees", () => {
    const root = drawScene(IN_FLIGHT).root;
    const water = plane(root);
    expect(water).not.toBeNull();
    expect(objects(root).every((element) => water?.contains(element))).toBe(true);
    const matrix = new DOMMatrix(getComputedStyle(water as HTMLElement).transform);
    expect(Math.atan2(matrix.m23, matrix.m22) * (180 / Math.PI)).toBeCloseTo(64, 0);
    expect(getComputedStyle(water as HTMLElement).transformStyle).toBe("preserve-3d");
  });

  it("every_foot_lies_below_the_horizon_with_forty_of_each_kind", () => {
    const names = (kind: string) => Array.from({ length: 40 }, (_, index) => `${kind} ${index}`);
    const root = drawScene(
      sceneOf({ stones: names("stone"), gates: names("gate"), posts: names("post") }),
    ).root;
    const horizon = one(root, "horizon").getBoundingClientRect().top;
    expect(objects(root)).toHaveLength(120);
    // CP-555: across the kinds too, each bottom edge stands strictly higher than the one before.
    expectStrictlyRising(bottoms(root));
    for (const element of objects(root)) {
      expect(element.getBoundingClientRect().bottom, element.dataset["sceneFor"]).toBeGreaterThan(
        horizon,
      );
    }
  });

  it("the_water_lines_are_a_2px_stroke_every_46px", () => {
    const lines = getComputedStyle(withGate().querySelector(".scene-water-lines") as Element);
    expect(lines.backgroundImage).toContain("repeating-linear-gradient");
    expect([...lines.backgroundImage.matchAll(/(\d+)px/g)].map((stop) => Number(stop[1]))).toEqual([
      0, 44, 44, 46,
    ]);
  });

  it("the_water_reaches_the_scenes_bottom_and_right_edges", () => {
    const root = withGate();
    const water = one(root, "water").getBoundingClientRect();
    const scene = sceneElement(root).getBoundingClientRect();
    expect(water.bottom).toBeGreaterThanOrEqual(scene.bottom - 0.5);
    expect(water.right).toBeGreaterThanOrEqual(scene.right - 0.5);
  });
});

describe.each([
  [1440, 900],
  [1280, 800],
])("the scene in a %i by %i window", (width, height) => {
  beforeEach(async () => {
    await page.viewport(width, height);
  });

  afterEach(async () => {
    await page.viewport(414, 896);
  });

  it("the_two_nearest_stones_and_their_ball_lie_clear_of_the_parts_the_header_and_the_trail_band", () => {
    const { root } = drawScene(
      running(sceneOf({ stones: ["plan", "review", "build"] }), "plan", "review"),
    );
    const reading = readingBoxes(root);
    expect(root.querySelector('[data-part="walked"]')).not.toBeNull();
    const [first, second] = objects(root);
    const raised = (mark: HTMLElement) => {
      const box = mark.getBoundingClientRect();
      return { left: box.left, right: box.right, top: box.top - 36, bottom: box.bottom };
    };
    const drawn = [first, second, ...marks(root, "ball")].map((element) =>
      marks(root, "ball").includes(element as HTMLElement)
        ? raised(element as HTMLElement)
        : (element as HTMLElement).getBoundingClientRect(),
    );
    expect(drawn).toHaveLength(4);
    for (const box of drawn) {
      for (const other of reading) expect(apart(box, other)).toBe(true);
    }
  });

  it("each_plate_lies_clear_of_the_parts_and_the_header_at_rest", () => {
    const { root } = drawScene(sceneOf({ gates: ["Station · drivers-and-pins"] }));
    const reading = readingBoxes(root);
    expect(plates(root)).toHaveLength(1);
    for (const plate of plates(root)) {
      for (const other of reading) expect(apart(plate.getBoundingClientRect(), other)).toBe(true);
    }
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
