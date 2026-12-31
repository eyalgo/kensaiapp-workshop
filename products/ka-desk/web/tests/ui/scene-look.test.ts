/** Layer 4: the drawn scene's look, held to `docs/DESIGN.md` and the approved reference. */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import { buttonLabelled, elementIn, press } from "./support/dom";
import { doneLine, projectViewOf, sceneOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";
import { contrast, readColour } from "./support/measure";
import {
  FULLEST_PATH,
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
  turnOf,
} from "./support/scene";

// DESIGN.md's colours, as the browser reports them.
const INK = "rgb(21, 23, 26)";
const PAPER = "rgb(251, 251, 246)";
const FINISH = "rgb(255, 200, 61)";
const PRIMARY = "rgb(31, 63, 209)";
const WHITE = "rgb(255, 255, 255)";

afterEach(() => document.body.replaceChildren());

/** The object of the given kind in the scene, with its one moving element when it has one. */
function shape(root: HTMLElement, kind: string): HTMLElement {
  const found = one(root, kind).querySelector<HTMLElement>("[data-motion]");
  expect(found, kind).not.toBeNull();
  return found as HTMLElement;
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

  it("no_two_stones_overlap_on_the_fullest_path", async () => {
    for (const width of [1440, 960]) {
      await page.viewport(width, 900);
      const { root } = drawScene(FULLEST_PATH);
      const ellipses = objects(root).map((stone) => {
        const box = stone.getBoundingClientRect();
        return {
          x: (box.left + box.right) / 2,
          y: (box.top + box.bottom) / 2,
          across: box.width / 2,
          down: box.height / 2,
        };
      });
      expect(ellipses).toHaveLength(17);
      ellipses.forEach((one, index) => {
        ellipses.slice(index + 1).forEach((other, further) => {
          // Two equal ellipses overlap exactly when their centres lie within the sum of the
          // semi-axes, taken as one ellipse.
          const reach =
            ((other.x - one.x) / (one.across + other.across)) ** 2 +
            ((other.y - one.y) / (one.down + other.down)) ** 2;
          expect(
            reach,
            `${width}: stones ${index} and ${index + 1 + further}`,
          ).toBeGreaterThanOrEqual(1);
        });
      });
    }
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
  [960, 900],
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

  it("at_rest_the_water_lines_the_horizon_and_the_sky_draw_where_they_did_inside_the_window", () => {
    const root = drawScene(sceneOf({ gates: ["Walk it"] })).root;
    const sky = one(root, "sky").getBoundingClientRect();
    const water = one(root, "water").getBoundingClientRect();
    const horizon = one(root, "horizon").getBoundingClientRect();
    const lines = elementIn(root, ".scene-water-lines");
    const { innerWidth: across, innerHeight: down } = window;
    // The lines' own left and width are read from their layout box, since their plane is tilted.
    expect(water.left + lines.offsetLeft).toBeCloseTo(across / 4, 0);
    expect(lines.offsetWidth).toBeCloseTo(across / 2, 0);
    expect(horizon.top).toBeCloseTo(down * 0.3, 0);
    expect(sky.bottom).toBeCloseTo(horizon.top, 0);
    expect(water.top).toBeCloseTo(horizon.top, 0);
    // Each layer reaches past the window's edges, so a turned scene still covers it.
    expect(sky.left).toBeLessThan(0);
    expect(sky.right).toBeGreaterThan(across);
    expect(sky.top).toBeLessThan(0);
    expect(water.left).toBeLessThan(0);
    expect(water.right).toBeGreaterThan(across);
    expect(water.bottom).toBeGreaterThan(down);
    expect(horizon.left).toBeLessThan(0);
    expect(horizon.right).toBeGreaterThan(across);
  });
});

describe("a done stone's look", () => {
  beforeEach(async () => {
    await page.viewport(1440, 900);
  });

  afterEach(async () => {
    await page.viewport(414, 896);
  });

  /** A done, a running and an ink stone, near to far, with a step line done under the change. */
  const view = (revision: number, reduced_motion: boolean) =>
    projectViewOf(
      {
        scene: {
          path: true,
          objects: [
            { key: "stone-0", kind: "stone", name: "plan", done: true },
            { key: "stone-1", kind: "stone", name: "build", running: true },
            { key: "stone-2", kind: "stone", name: "review" },
          ],
        },
        parts: [
          {
            key: "stands",
            heading: "Where the project stands",
            lines: [
              {
                key: "change",
                text: "Change in flight: first",
                lines: [doneLine("step-0", "Step: plan")],
              },
            ],
          },
        ],
      },
      { revision, reduced_motion },
    );

  it("a_done_stone_is_filled_with_the_primary_colour_with_no_ink_ring_and_no_ball_and_differs_from_a_running_and_an_ink_stone", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(view(1, true));

    const [done, lit, dark] = objects(root);
    const look = getComputedStyle(done as HTMLElement);
    expect(look.backgroundColor).toBe(PRIMARY);
    expect(look.boxShadow).toBe("rgb(127, 179, 157) 0px 16px 0px -2px");
    expect(done?.querySelector('[data-scene-mark="ball"]')).toBeNull();
    expect(getComputedStyle(lit as HTMLElement).backgroundColor).toBe(PAPER);
    expect(getComputedStyle(dark as HTMLElement).backgroundColor).toBe(INK);
    expect(look.backgroundColor).not.toBe(getComputedStyle(lit as HTMLElement).backgroundColor);
    expect(look.backgroundColor).not.toBe(getComputedStyle(dark as HTMLElement).backgroundColor);
  });

  it("a_done_stone_holds_three_to_one_against_the_water_behind_it", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(view(1, true));

    const [done] = objects(root);
    const stone = readColour(getComputedStyle(done as HTMLElement).backgroundColor);
    expect(stone).toEqual(readColour(PRIMARY));
    const water = readColour(getComputedStyle(one(root, "water")).backgroundColor);
    expect(contrast(stone, water)).toBeGreaterThanOrEqual(3);
  });

  it("with_pause_on_and_with_reduced_motion_emulated_a_done_stone_runs_no_animation", () => {
    for (const paused of [true, false]) {
      const { root, renderer } = mountRenderer();
      renderer.draw(view(1, !paused));
      if (paused) press(buttonLabelled(root, "Pause motion"));

      const [done] = objects(root);
      const word = elementIn(root, ".line-state");
      expect(done?.classList.contains("scene-stone-done")).toBe(true);
      expect(word.textContent).toBe("done");
      for (const element of [done as HTMLElement, word]) {
        expect(getComputedStyle(element).animationName).toBe("none");
        expect(element.getAnimations()).toEqual([]);
      }
      expect(document.getAnimations().filter((each) => each.playState === "running")).toEqual([]);
    }
  });
});

describe("a stone's words' look", () => {
  beforeEach(async () => {
    await page.viewport(1440, 900);
  });

  afterEach(async () => {
    await page.viewport(414, 896);
  });

  const AUDIT = "Implementation Audit";

  /** One stone with the given words, drawn as running, as done, or as neither. */
  function drawn(state: "running" | "done" | "bare") {
    const scene = sceneOf({ stones: ["audit"], stoneWords: [AUDIT] });
    const stated = {
      running: running(scene, "audit"),
      done: { ...scene, objects: scene.objects.map((object) => ({ ...object, done: true })) },
      bare: scene,
    }[state];
    const mounted = drawScene(stated);
    const [stone] = objects(mounted.root) as [HTMLElement];
    const [words] = stoneWords(mounted.root) as [HTMLElement];
    return { ...mounted, stone, words };
  }

  it("a_done_stones_words_are_white_and_hold_four_and_a_half_to_one_against_the_stone", () => {
    const { stone, words } = drawn("done");
    const look = getComputedStyle(words);
    expect(look.color).toBe(WHITE);
    const ratio = contrast(
      readColour(look.color),
      readColour(getComputedStyle(stone).backgroundColor),
    );
    expect(ratio).toBeGreaterThanOrEqual(4.5);
  });

  it("a_running_stones_words_are_primary_blue_and_hold_four_and_a_half_to_one_against_the_stone", () => {
    const { stone, words } = drawn("running");
    const look = getComputedStyle(words);
    expect(look.color).toBe(PRIMARY);
    const ratio = contrast(
      readColour(look.color),
      readColour(getComputedStyle(stone).backgroundColor),
    );
    expect(ratio).toBeGreaterThanOrEqual(4.5);
  });

  it("a_running_stone_turned_done_changes_its_words_colour_with_the_stone", () => {
    const { root, renderer, words } = drawn("running");
    expect(getComputedStyle(words).color).toBe(PRIMARY);
    const scene = sceneOf({ stones: ["audit"], stoneWords: ["Audit"] });
    const done = { ...scene, objects: scene.objects.map((object) => ({ ...object, done: true })) };
    renderer.draw({ ...projectViewOf({ scene: done }), revision: 2 });
    expect(stoneWords(root)).toEqual([words]);
    expect(getComputedStyle(words).color).toBe(WHITE);
  });

  it("the_words_stand_upright_facing_the_viewer", () => {
    const { words } = drawn("done");
    expect(turnOf(words).x).toBeCloseTo(-64, 0);
  });

  it("the_words_stand_lifted_off_the_stones_surface", () => {
    const { words } = drawn("done");
    const matrix = new DOMMatrix(getComputedStyle(words).transform);
    expect(matrix.m43).toBeGreaterThanOrEqual(words.offsetHeight / 2);
  });

  it("the_words_are_in_the_scene_type_on_one_line_and_never_cut", () => {
    const { words } = drawn("done");
    const look = getComputedStyle(words);
    expect(look.fontFamily.startsWith('"Space Grotesk"')).toBe(true);
    expect(look.fontWeight).toBe("500");
    expect(look.whiteSpace).toBe("nowrap");
    expect(look.textOverflow).not.toBe("ellipsis");
    expect(look.overflowX).toBe("visible");
    expect(words.scrollWidth).toBeLessThanOrEqual(words.clientWidth);
  });

  it("the_words_are_drawn_over_their_stones_ball", async () => {
    const { root, words } = drawn("running");
    const [ball] = marks(root, "ball") as [HTMLElement];
    // The layout keeps the ball clear of the words (CP-707), so the ball is moved down the plane
    // here, onto the words, to read which of the two is painted over the other.
    // The words' box is filled with a colour nothing else in the scene has, so a pixel of it says who is on top.
    words.style.setProperty("background-color", "rgb(255, 0, 255)");
    const overlap = () => {
      const a = words.getBoundingClientRect();
      const b = ball.getBoundingClientRect();
      return {
        left: Math.max(a.left, b.left),
        right: Math.min(a.right, b.right),
        top: Math.max(a.top, b.top),
        bottom: Math.min(a.bottom, b.bottom),
      };
    };
    for (let down = 0; down <= 200; down += 4) {
      ball.style.setProperty("translate", `0px ${down}px`);
      const now = overlap();
      if (now.bottom - now.top > 8 && now.right - now.left > 8) break;
    }
    const box = overlap();
    expect(box.right - box.left, "the words and the ball overlap across").toBeGreaterThan(4);
    expect(box.bottom - box.top, "the words and the ball overlap down").toBeGreaterThan(4);
    const scene = sceneElement(root);
    const shot = new Image();
    shot.src = `data:image/png;base64,${await page.screenshot({ element: scene, save: false })}`;
    await shot.decode();
    const canvas = document.createElement("canvas");
    [canvas.width, canvas.height] = [shot.width, shot.height];
    const context = canvas.getContext("2d");
    if (context === null) throw new Error("no 2d canvas to read the screenshot");
    context.drawImage(shot, 0, 0);
    const frame = scene.getBoundingClientRect();
    const scale = shot.width / frame.width;
    // Glyph edges blend with the fill, so the overlap is read over a grid, and the words' own fill
    // must show in it: were the ball painted over the words, none of the overlap would.
    const fills = [...Array(25).keys()].filter((at) => {
      const x = box.left + ((box.right - box.left) * ((at % 5) + 0.5)) / 5;
      const y = box.top + ((box.bottom - box.top) * (Math.floor(at / 5) + 0.5)) / 5;
      const [r, g, b] = context.getImageData(
        Math.round((x - frame.left) * scale),
        Math.round((y - frame.top) * scale),
        1,
        1,
      ).data;
      return r === 255 && g === 0 && b === 255;
    });
    expect(fills.length, "the words' own fill shows over the ball").toBeGreaterThan(0);
  });
});
