import { afterEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import {
  contrast,
  groundOf,
  ownText,
  readColour,
  shownElements,
  textGroundOf,
} from "./support/measure";
import { fieldOf, projectViewOf, rowOf, sceneOf } from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";
import { eachBody } from "./support/screens";

afterEach(async () => {
  document.documentElement.style.removeProperty("font-size");
  document.body.replaceChildren();
  await page.viewport(414, 896);
});

function expectNothingCutOrScrolling(root: HTMLElement): void {
  const scroller = document.scrollingElement;
  expect(scroller?.scrollWidth ?? 0).toBeLessThanOrEqual(window.innerWidth);
  // The scene is cropped by the window below 1280 pixels, behind the reading column (DESIGN
  // § Layout; CP-552), so its shapes may reach past the window's edges; what it fixes of a plate
  // below that width is the plate's wholeness, which scene.test.ts holds.
  for (const element of shownElements(root).filter((shown) => !shown.closest("[data-scene]"))) {
    const rect = element.getBoundingClientRect();
    expect(rect.left, element.className).toBeGreaterThanOrEqual(-0.5);
    expect(rect.right, element.className).toBeLessThanOrEqual(window.innerWidth + 0.5);
    expect(element.scrollWidth, element.className).toBeLessThanOrEqual(element.clientWidth + 1);
  }
}

describe("reflow", () => {
  it("at_320px_wide_no_body_scrolls_horizontally_and_every_control_and_line_is_visible_and_uncut", async () => {
    await page.viewport(320, 700);
    eachBody((root) => expectNothingCutOrScrolling(root));
  });

  it("the_list_with_its_field_is_uncut_at_320_pixels_and_200_percent_text", async () => {
    await page.viewport(320, 700);
    document.documentElement.style.fontSize = "200%";
    const { root, renderer } = mountRenderer();
    renderer.draw(
      listView([
        rowOf("alpha", {
          field: fieldOf({ refusal: "That project could not be opened here", offered: true }),
          open_now: { project: "tracker18", text: "Open now: tracker18" },
        }),
      ]),
    );
    expectNothingCutOrScrolling(root);
  });

  it("at_200_percent_text_the_same_holds", async () => {
    await page.viewport(320, 700);
    document.documentElement.style.fontSize = "200%";
    eachBody((root) => expectNothingCutOrScrolling(root));
  });
});

describe("contrast", () => {
  it("text_contrast_is_at_least_4_5_to_1_and_large_text_and_controls_3_to_1_from_computed_colours", () => {
    eachBody((root) => {
      for (const element of shownElements(root)) {
        const style = getComputedStyle(element);
        const ground = groundOf(element);
        if (ownText(element) !== "") {
          // A text stands on its own element's fill when it has one, never on what lies behind that.
          const size = Number.parseFloat(style.fontSize);
          const large = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700);
          const ratio = contrast(readColour(style.color), textGroundOf(element));
          expect(ratio, `${element.className} "${ownText(element)}"`).toBeGreaterThanOrEqual(
            large ? 3 : 4.5,
          );
        }
        if (element.matches("button")) {
          const edge =
            Number.parseFloat(style.borderTopWidth) > 0
              ? style.borderTopColor
              : style.backgroundColor;
          expect(contrast(readColour(edge), ground), element.className).toBeGreaterThanOrEqual(3);
        }
      }
    });
  });

  it("text_contrast_is_at_least_4_5_to_1_on_the_reading_line", () => {
    const { root, renderer } = mountRenderer();
    const lines = [
      { key: "changed-change-step-withdrawn", text: "A reading is withdrawn · just now" },
      { key: "changed-walk-states-back", text: "A reading is back · 2 min ago" },
    ].map((one) => ({ ...one, marks_change: true }));
    renderer.draw(
      projectViewOf({
        parts: [{ key: "running", heading: "Running now", lines }],
        scene: sceneOf({ stones: ["plan"], gates: ["Walk it"] }),
      }),
    );

    for (const { text } of lines) {
      const found = [...root.querySelectorAll<HTMLElement>(".line-text")].find(
        (element) => element.textContent === text,
      );
      expect(found, text).toBeDefined();
      const element = found as HTMLElement;
      const ratio = contrast(readColour(getComputedStyle(element).color), groundOf(element));
      expect(ratio, text).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(
      projectViewOf({
        lost: "The server cannot be reached; last read 3 s ago",
        reading_again: "Reading again",
        scene: sceneOf({ stones: ["plan"], gates: ["Walk it"] }),
      }),
    );
    const view = root.querySelector(".project-view") as HTMLElement;
    expect(readColour(getComputedStyle(view).backgroundColor).a).toBe(0);
    const opaque = ["--paper", "--white"].map((token) => {
      const probe = document.body.appendChild(document.createElement("div"));
      probe.style.background = `var(${token})`;
      const colour = getComputedStyle(probe).backgroundColor;
      probe.remove();
      return colour;
    });
    const texts = shownElements(view).filter((element) => ownText(element) !== "");
    expect(texts.length).toBeGreaterThan(0);
    for (const element of texts) {
      let node: Element | null = element;
      while (node !== null && readColour(getComputedStyle(node).backgroundColor).a === 0) {
        node = node.parentElement;
      }
      expect(node !== null && view.contains(node) && node !== view, ownText(element)).toBe(true);
      expect(opaque, ownText(element)).toContain(getComputedStyle(node as Element).backgroundColor);
    }
  });
});

describe("the ground behind what is read", () => {
  it("the_header_and_every_part_draw_on_opaque_paper_so_no_cloud_or_turn_is_their_ground", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf());
    const surfaces = [...root.querySelectorAll<HTMLElement>("header, .project-view section")];

    expect(surfaces.length).toBeGreaterThanOrEqual(6);
    for (const surface of surfaces) {
      const colour = getComputedStyle(surface).backgroundColor;
      expect(colour, surface.className).toMatch(/^rgb\(/);
    }
  });
});
