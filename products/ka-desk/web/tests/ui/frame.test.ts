import { afterEach, describe, expect, it } from "vitest";
import { page, userEvent } from "vitest/browser";
import "../../src/style.css";
import type { Part } from "../../src/bridge";
import { buttonLabelled, press } from "./support/dom";
import { fieldOf, PARTS, projectViewOf, rowOf, sceneOf } from "./support/fixtures";
import { ownText, shownElements } from "./support/measure";
import { mountRenderer } from "./support/renderer";

const LEFT = ["waits", "running", "next"] as const;

afterEach(async () => {
  document.documentElement.style.removeProperty("font-size");
  document.documentElement.style.removeProperty("scrollbar-width");
  window.scrollTo(0, 0);
  document.body.replaceChildren();
  await page.viewport(414, 896);
});

function shown(parts: readonly Part[] = PARTS) {
  const mounted = mountRenderer();
  mounted.renderer.draw(
    projectViewOf({
      parts: [...parts],
      list: [rowOf("alpha", { field: fieldOf() }), rowOf("beta")],
      scene: sceneOf({ stones: ["plan", "review"], gates: ["Walk it"], posts: ["Harbour gate"] }),
    }),
  );
  return mounted;
}

function part(root: HTMLElement, key: string): HTMLElement {
  const found = root.querySelector<HTMLElement>(`[data-part="${key}"]`);
  if (found === null) throw new Error(`no part ${key}`);
  return found;
}

function box(root: HTMLElement, key: string): DOMRect {
  return part(root, key).getBoundingClientRect();
}

/** The five parts with so many lines under one of them that the page has to scroll. */
function tall(key: string): Part[] {
  return PARTS.map((each) =>
    each.key === key
      ? {
          ...each,
          lines: Array.from({ length: 60 }, (_, index) => ({ key: `t${index}`, text: "A line" })),
        }
      : each,
  );
}

function expectColumns(root: HTMLElement): void {
  const centre = window.innerWidth / 2;
  for (const key of LEFT) expect(box(root, key).right, key).toBeLessThan(centre);
  expect(box(root, "running").top).toBeGreaterThanOrEqual(box(root, "waits").bottom);
  expect(box(root, "next").top).toBeGreaterThanOrEqual(box(root, "running").bottom);
  expect(box(root, "stands").left).toBeGreaterThan(centre);
}

function expectNoSidewaysScroll(): void {
  expect(document.scrollingElement?.scrollWidth ?? 0).toBeLessThanOrEqual(window.innerWidth);
}

function expectBandBetweenTheColumns(root: HTMLElement): void {
  const band = box(root, "walked");
  expect(Math.abs(band.left + band.width / 2 - window.innerWidth / 2)).toBeLessThanOrEqual(1);
  expect(band.top).toBeGreaterThan(window.innerHeight / 2);
  for (const key of LEFT) expect(band.left, key).toBeGreaterThanOrEqual(box(root, key).right);
  expect(band.right).toBeLessThanOrEqual(box(root, "stands").left);
}

/** Where the element's own face points once every transform on and above it is applied. */
function facing(element: Element) {
  let composed = new DOMMatrix();
  for (let node: Element | null = element; node !== null; node = node.parentElement) {
    const { transform } = getComputedStyle(node);
    if (transform !== "none") composed = new DOMMatrix(transform).multiply(composed);
  }
  const { m11, m12, m13, m21, m22, m23 } = composed;
  return {
    x: m12 * m23 - m13 * m22,
    y: m13 * m21 - m11 * m23,
    z: m11 * m22 - m12 * m21,
    across: m11,
    down: m22,
  };
}

function expectFlatInOneColumn(root: HTMLElement): void {
  const parts = [...root.querySelectorAll<HTMLElement>("[data-part]")];
  expect(parts.map((each) => each.dataset["part"])).toEqual(PARTS.map((each) => each.key));
  for (const each of parts) expect(getComputedStyle(each).transform).toBe("none");
  const boxes = parts.map((each) => each.getBoundingClientRect());
  boxes.slice(1).forEach((later, index) => {
    const earlier = boxes[index] as DOMRect;
    expect(later.top).toBeGreaterThanOrEqual(earlier.bottom);
    expect(Math.abs(later.left - earlier.left)).toBeLessThanOrEqual(0.5);
    expect(Math.abs(later.width - earlier.width)).toBeLessThanOrEqual(0.5);
  });
  expectNoSidewaysScroll();
}

/** The control and its focus ring are inside the window, and nothing is drawn over either. */
function expectInTheWindowAndUncovered(control: Element): void {
  const rect = control.getBoundingClientRect();
  const reach = 5;
  const named = `${control.className} "${control.textContent}"`;
  expect(rect.left - reach, named).toBeGreaterThanOrEqual(-0.5);
  expect(rect.top - reach, named).toBeGreaterThanOrEqual(-0.5);
  expect(rect.right + reach, named).toBeLessThanOrEqual(window.innerWidth + 0.5);
  expect(rect.bottom + reach, named).toBeLessThanOrEqual(window.innerHeight + 0.5);
  const centre = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
  expect(control.contains(centre), named).toBe(true);
  for (const x of [rect.left - 4, rect.right + 4]) {
    for (const y of [rect.top - 4, rect.bottom + 4]) {
      const hit = document.elementFromPoint(x, y);
      expect(hit !== null && (control.contains(hit) || hit.contains(control)), named).toBe(true);
    }
  }
}

/** Tabs from the first control under `within` to the last, checking each as it takes focus. */
async function expectEachTabStopUncovered(within: HTMLElement): Promise<void> {
  const controls = [...within.querySelectorAll<HTMLElement>("button, a[href], input")].filter(
    (control) => control.checkVisibility() && !control.closest("[hidden], [inert]"),
  );
  expect(controls.length).toBeGreaterThan(0);
  (document.activeElement as HTMLElement | null)?.blur();
  controls[0]?.focus();
  const reached = new Set<Element>();
  for (let step = 0; step < controls.length; step += 1) {
    const active = document.activeElement as Element;
    reached.add(active);
    expectInTheWindowAndUncovered(active);
    if (step < controls.length - 1) await userEvent.tab();
  }
  expect(reached.size).toBe(controls.length);
}

const SIZES = [
  { name: "1440 wide", width: 1440, height: 900, text: "100%" },
  { name: "320 wide", width: 320, height: 700, text: "100%" },
  { name: "200% text", width: 1440, height: 900, text: "200%" },
] as const;

describe("the frame in a wide window", () => {
  it("in_a_wide_window_each_part_stands_in_its_column", async () => {
    await page.viewport(1440, 900);
    expectColumns(shown().root);
  });

  it("the_trail_band_is_centred_at_the_bottom_between_the_columns", async () => {
    await page.viewport(1440, 900);
    expectBandBetweenTheColumns(shown().root);
    for (const key of ["running", "stands"]) {
      const { root } = shown(tall(key));
      expect(document.scrollingElement?.scrollHeight ?? 0).toBeGreaterThan(window.innerHeight);
      expectBandBetweenTheColumns(root);
    }
  });

  it("a_tall_part_in_one_column_does_not_push_the_other_columns_parts_apart", async () => {
    await page.viewport(1440, 900);
    const { root } = shown(tall("stands"));
    expect(box(root, "running").top - box(root, "waits").bottom).toBeLessThan(30);
    expect(box(root, "next").top - box(root, "running").bottom).toBeLessThan(30);
  });

  // CP-454: "the columns stand at the window's outer edges, with the scene's centre between them";
  // DESIGN.md § Layout: "The columns remain at the outside edges, leaving the extra width to the
  // landscape."
  it("the_columns_stand_at_the_windows_outer_edges_with_the_landscape_between_them", async () => {
    for (const width of [1440, 960]) {
      await page.viewport(width, 900);
      const { root } = shown();
      const left = LEFT.map((key) => box(root, key));
      const stands = box(root, "stands");
      for (const each of left) {
        expect(Math.abs(each.left - (left[0]?.left ?? 0)), `${width}`).toBeLessThanOrEqual(0.5);
      }
      const leftMargin = left[0]?.left ?? 0;
      const rightMargin = window.innerWidth - stands.right;
      expect(Math.abs(leftMargin - rightMargin), `${width}`).toBeLessThanOrEqual(1);
      const between = stands.left - Math.max(...left.map((each) => each.right));
      expect(leftMargin, `${width}`).toBeLessThan(between);
    }
  });

  it("two_columns_hold_at_960_pixels_wide", async () => {
    await page.viewport(960, 900);
    const { root } = shown();
    expectColumns(root);
    expectBandBetweenTheColumns(root);
    expectNoSidewaysScroll();
  });

  it("the_left_column_faces_the_centre_the_right_column_and_the_trail_band_face_straight", async () => {
    for (const width of [1440, 960]) {
      await page.viewport(width, 900);
      const { root } = shown();
      for (const key of LEFT)
        expect(facing(part(root, key)).x, `${key} at ${width}`).toBeGreaterThan(0.02);
      expect(Math.abs(facing(part(root, "stands")).x), `stands at ${width}`).toBeLessThan(0.001);
      expect(Math.abs(facing(part(root, "walked")).x), `walked at ${width}`).toBeLessThan(0.001);
      const rightMargin = window.innerWidth - box(root, "stands").right;
      expect(
        Math.abs(rightMargin - box(root, "waits").left),
        `margins at ${width}`,
      ).toBeLessThanOrEqual(1);
      for (const { key } of PARTS) {
        const face = facing(part(root, key));
        expect(Math.abs(face.y), key).toBeLessThan(0.02);
        expect(face.z, key).toBeGreaterThan(0);
        expect(face.across, key).toBeGreaterThan(0);
        expect(face.down, key).toBeGreaterThan(0);
      }
      document.body.replaceChildren();
    }
  });

  it("the_first_three_parts_fit_the_wide_window_on_a_large_project", async () => {
    await page.viewport(1440, 900);
    const steps = ["specs", "design", "plan", "build", "review", "close"];
    const large: Part[] = [
      {
        key: "waits",
        heading: "Waiting on you",
        lines: [{ key: "w1", text: "A question about the route", path: "/work/alpha/state/q.md" }],
      },
      {
        key: "running",
        heading: "Running now",
        lines: [
          {
            key: "run",
            text: "A change walk",
            lines: steps.map((step) => ({ key: step, text: `Step: ${step}` })),
          },
        ],
      },
      {
        key: "stands",
        heading: "Where it stands",
        lines: [
          {
            key: "seed",
            text: "A seed whose name runs on: look at the whole project and read where it stands without opening a single file",
          },
          { key: "station", text: "Station: draw the scene and the turned columns" },
          { key: "finish", text: "Finish line: the owner steers from one window" },
        ],
      },
      { key: "next", heading: "What comes next", lines: [{ key: "n", text: "Walk it" }] },
      { key: "walked", heading: "Walked so far", lines: [{ key: "d", text: "79 stations" }] },
    ];
    const { root } = shown(large);
    for (const key of ["waits", "running", "stands"]) {
      expect(box(root, key).top, key).toBeGreaterThanOrEqual(0);
      expect(box(root, key).bottom, key).toBeLessThanOrEqual(window.innerHeight);
    }
    expect(window.scrollY).toBe(0);
  });
});

describe("the frame in a narrow window or with large text", () => {
  it("below_960_pixels_and_at_200_percent_text_the_parts_stand_flat_in_one_column", async () => {
    for (const size of [
      { width: 959, height: 900, text: "100%" },
      { width: 320, height: 700, text: "100%" },
      { width: 1440, height: 900, text: "200%" },
    ]) {
      await page.viewport(size.width, size.height);
      document.documentElement.style.fontSize = size.text;
      expectFlatInOneColumn(shown().root);
    }
  });
});

/**
 * Makes the scene answer hit tests for the rest of the test. The scene is inert and takes no
 * pointer, so a hit test passes through it wherever it is painted; once it answers, a hit test at a
 * point shows whether the scene is painted over what stands there.
 */
function letTheSceneBeHit(root: HTMLElement): void {
  const style = document.createElement("style");
  style.textContent = "[data-scene], [data-scene] * { pointer-events: auto !important; }";
  root.append(style);
  root.querySelector("[data-scene]")?.removeAttribute("inert");
}

/** Every element under `within` that shows text of its own or is a control. */
function readOrUsed(within: HTMLElement): HTMLElement[] {
  return shownElements(within).filter(
    (element) =>
      (ownText(element) !== "" || element.matches("button, a[href], input")) &&
      element.checkVisibility(),
  );
}

/** The scene is painted over no part of what each element shows, wherever it scrolls to. */
function expectNothingOfTheSceneOver(elements: readonly HTMLElement[]): void {
  const scene = document.querySelector("[data-scene]");
  expect(elements.length).toBeGreaterThan(0);
  for (const element of elements) {
    element.scrollIntoView({ block: "center", inline: "nearest" });
    const rect = element.getBoundingClientRect();
    const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
    const named = `${element.className} "${ownText(element)}"`;
    expect(hit, named).not.toBeNull();
    expect(scene?.contains(hit), named).toBe(false);
  }
}

describe("the layer order", () => {
  // CP-460 and DESIGN.md's layer order: the scene is the back layer. The hit tests above cannot
  // show it, because an inert scene is passed through wherever it is painted.
  it.each(SIZES)(
    "the_scene_is_painted_under_every_line_and_control_of_the_view_and_the_list_layer: $name",
    async (size) => {
      await page.viewport(size.width, size.height);
      document.documentElement.style.fontSize = size.text;
      const { root } = shown();
      letTheSceneBeHit(root);
      expectNothingOfTheSceneOver(readOrUsed(root));
      press(root.querySelector(":scope > header button") as Element);
      const layer = root.querySelector<HTMLElement>(".list-layer");
      expect(layer).not.toBeNull();
      expectNothingOfTheSceneOver(readOrUsed(layer as HTMLElement));
    },
  );
});

describe("focus and layers", () => {
  it.each(SIZES)(
    "each_focused_control_lies_in_the_window_with_nothing_over_it: $name",
    async (size) => {
      await page.viewport(size.width, size.height);
      document.documentElement.style.fontSize = size.text;
      await expectEachTabStopUncovered(shown().root);
    },
  );

  it.each(SIZES)(
    "the_list_layers_controls_are_over_the_scene_and_the_parts: $name",
    async (size) => {
      await page.viewport(size.width, size.height);
      document.documentElement.style.fontSize = size.text;
      const { root } = shown();
      press(root.querySelector(":scope > header button") as Element);
      const layer = root.querySelector<HTMLElement>(".list-layer");
      expect(layer).not.toBeNull();
      await expectEachTabStopUncovered(layer as HTMLElement);
    },
  );
});

describe("the header with the pause control", () => {
  it("with_pause_and_reduced_on_over_the_list_layer_the_header_wraps_covers_no_part_or_layer_content_and_hides_no_focus_ring", () => {
    // The layer makes the page scroll, and a drawn scrollbar answers the hit test over the last
    // pixels of the window, which says nothing about what the header covers.
    document.documentElement.style.setProperty("scrollbar-width", "none");
    const { root } = shown();
    const banner = root.querySelector<HTMLElement>(":scope > header");
    const control = buttonLabelled(root, "Pause motion");
    if (banner === null || control === null) throw new Error("no banner or no pause control");
    press(control);
    press(root.querySelector(".header-project-name"));
    control.focus();

    const header = banner.getBoundingClientRect();
    const words = [...banner.querySelectorAll<HTMLElement>(".motion-word")];
    expect(words).toHaveLength(2);
    // Wrapped: the control and its words stand below the project's own buttons.
    const project = banner.querySelector(".header-project");
    expect(control.getBoundingClientRect().top).toBeGreaterThanOrEqual(
      project?.getBoundingClientRect().top ?? Infinity,
    );
    for (const element of [...words, control]) {
      const rect = element.getBoundingClientRect();
      expect(rect.left).toBeGreaterThanOrEqual(0);
      expect(rect.right).toBeLessThanOrEqual(window.innerWidth);
      expect(rect.top).toBeGreaterThanOrEqual(header.top);
      expect(rect.bottom).toBeLessThanOrEqual(header.bottom);
    }
    for (const each of root.querySelectorAll("[data-part], .list-layer .project-list")) {
      expect(each.getBoundingClientRect().top).toBeGreaterThanOrEqual(header.bottom);
    }
    const style = getComputedStyle(control);
    const reach = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    expect(reach).toBeGreaterThan(0);
    const rect = control.getBoundingClientRect();
    expect(rect.bottom + reach).toBeLessThanOrEqual(header.bottom);
    expect(rect.right + reach).toBeLessThanOrEqual(window.innerWidth);
    const middle = rect.top + rect.height / 2;
    for (const [x, y] of [
      [rect.left - reach + 1, middle],
      [rect.right + reach - 1, middle],
      [rect.left + rect.width / 2, rect.top - reach + 1],
      [rect.left + rect.width / 2, rect.bottom + reach - 1],
    ] as const) {
      const hit = document.elementFromPoint(x, y);
      expect(banner.contains(hit)).toBe(true);
    }
  });
});
