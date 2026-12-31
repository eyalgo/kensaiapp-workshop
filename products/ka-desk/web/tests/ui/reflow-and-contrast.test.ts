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
import {
  FIRST_USE,
  doneLine,
  fieldOf,
  projectViewOf,
  rowOf,
  sceneOf,
  viewOf,
} from "./support/fixtures";
import { elementIn, press } from "./support/dom";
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
        parts: [{ key: "stands", heading: "Where the project stands", lines }],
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
    const scene = view.querySelector("[data-scene]") as HTMLElement;
    for (const element of texts.filter((text) => scene.contains(text))) {
      expect(element.matches('[data-scene-object="plate"], .scene-stone-words')).toBe(true);
    }
    for (const element of texts.filter((text) => !text.matches(".scene-stone-words"))) {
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
  const PLATES = "h1, button, .header-state, .header-mark, .header-old, .motion-word";

  /** Calls `check` on the project view, the first-use screen and the project view with the list layer open. */
  function eachHeaderScreen(check: (root: HTMLElement) => void): void {
    type Renderer = ReturnType<typeof mountRenderer>["renderer"];
    const draws: ((renderer: Renderer, root: HTMLElement) => void)[] = [
      (renderer) =>
        renderer.draw(
          projectViewOf({
            old: "Old: read 12 s ago",
            state_mark: { key: "mark-1", text: "Updated · just now" },
          }),
        ),
      (renderer) => renderer.draw(viewOf(FIRST_USE)),
      (renderer, root) => {
        renderer.draw(projectViewOf());
        press(root.querySelector(".header-project-name"));
      },
    ];
    for (const draw of draws) {
      const { root, renderer } = mountRenderer();
      draw(renderer, root);
      check(root);
    }
  }

  it("the_header_draws_no_ground_and_every_header_text_stands_on_an_opaque_outlined_plate", () => {
    const INK = "rgb(21, 23, 26)";
    eachHeaderScreen((root) => {
      const banner = elementIn(root, ":scope > header");
      const plates = [...banner.querySelectorAll<HTMLElement>(PLATES)];
      expect(plates.length).toBeGreaterThanOrEqual(2);
      for (const element of [banner, ...banner.querySelectorAll<HTMLElement>("*")]) {
        if (plates.includes(element)) continue;
        expect(readColour(getComputedStyle(element).backgroundColor).a, element.className).toBe(0);
      }
      const texts = [...banner.querySelectorAll<HTMLElement>("*")].filter((e) => ownText(e) !== "");
      expect(texts.length).toBeGreaterThan(0);
      for (const text of texts) {
        expect(["/", "·"], ownText(text)).not.toContain(ownText(text));
        let node: Element | null = text;
        while (node !== null && readColour(getComputedStyle(node).backgroundColor).a === 0) {
          node = node.parentElement;
        }
        if (node === null || node === banner || !banner.contains(node)) {
          throw new Error(`"${ownText(text)}" stands on no plate inside the banner`);
        }
        const style = getComputedStyle(node);
        expect(readColour(style.backgroundColor).a, ownText(text)).toBe(1);
        for (const side of ["Top", "Right", "Bottom", "Left"] as const) {
          expect(
            [style[`border${side}Width`], style[`border${side}Style`], style[`border${side}Color`]],
            `${ownText(text)} ${side}`,
          ).toEqual(["1.5px", "solid", INK]);
        }
      }
    });
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf());
    for (const part of root.querySelectorAll(".project-view section")) {
      expect(readColour(getComputedStyle(part).backgroundColor).a, part.className).toBe(1);
    }
  });

  it("at_320px_and_at_200_percent_text_every_header_plate_is_one_box_and_a_long_state_wraps_inside_its_chip", async () => {
    await page.viewport(320, 700);
    document.documentElement.style.fontSize = "200%";
    const { root, renderer } = mountRenderer();
    renderer.draw(
      projectViewOf(
        {
          state: "State cannot be shown yet while the walk is read again by the server",
          state_kind: "other",
          old: "Old: read 12 s ago",
          state_mark: { key: "mark-1", text: "Updated · just now" },
        },
        { reduced_motion: true },
      ),
    );
    press(root.querySelector(".pause-control"));
    const banner = elementIn(root, ":scope > header");
    const plates = [...banner.querySelectorAll<HTMLElement>(PLATES)];
    expect(plates.map((plate) => plate.className)).toEqual(
      expect.arrayContaining(["header-state", "header-mark", "header-old", "motion-word"]),
    );
    for (const plate of plates) expect(plate.getClientRects(), plate.className).toHaveLength(1);
    const state = elementIn(banner, ".header-state");
    const chip = state.getBoundingClientRect();
    const words = document.createRange();
    words.selectNodeContents(state);
    const lines = [...words.getClientRects()];
    expect(lines.length).toBeGreaterThan(1);
    for (const line of lines) {
      expect(line.left).toBeGreaterThanOrEqual(chip.left - 0.5);
      expect(line.right).toBeLessThanOrEqual(chip.right + 0.5);
      expect(line.top).toBeGreaterThanOrEqual(chip.top - 0.5);
      expect(line.bottom).toBeLessThanOrEqual(chip.bottom + 0.5);
    }
    expectNothingCutOrScrolling(root);
  });
});

describe("the done word's chip", () => {
  const withDone = (text = "done") =>
    projectViewOf({
      parts: [
        {
          key: "stands",
          heading: "Where the project stands",
          lines: [
            {
              key: "change",
              text: "Change in flight: first",
              lines: [doneLine("step-0", "Step: plan", { state: { kind: "done", text } })],
            },
          ],
        },
      ],
    });

  it("the_done_word_stands_on_an_outlined_rounded_chip_with_primary_words_on_white_holding_four_and_a_half_to_one", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(withDone());

    const chip = getComputedStyle(elementIn(root, ".line-state"));
    expect(chip.color).toBe("rgb(31, 63, 209)");
    expect(chip.backgroundColor).toBe("rgb(255, 255, 255)");
    expect([chip.borderTopWidth, chip.borderTopStyle, chip.borderTopColor]).toEqual([
      "1.5px",
      "solid",
      "rgb(21, 23, 26)",
    ]);
    expect(Number.parseFloat(chip.borderTopLeftRadius)).toBeGreaterThanOrEqual(100);
    expect(
      contrast(readColour(chip.color), readColour(chip.backgroundColor)),
    ).toBeGreaterThanOrEqual(4.5);
  });

  it("a_done_word_wraps_inside_its_row_at_320_pixels_and_at_200_percent", async () => {
    await page.viewport(320, 700);
    document.documentElement.style.fontSize = "200%";
    const { root, renderer } = mountRenderer();
    renderer.draw(withDone("done ".repeat(12).trim()));

    const word = elementIn(root, ".line-state");
    const rowBox = (word.parentElement as HTMLElement).getBoundingClientRect();
    const chip = word.getBoundingClientRect();
    expect(word.getClientRects()).toHaveLength(1);
    expect(chip.left).toBeGreaterThanOrEqual(rowBox.left - 0.5);
    expect(chip.right).toBeLessThanOrEqual(rowBox.right + 0.5);
    const words = document.createRange();
    words.selectNodeContents(word);
    expect([...words.getClientRects()].length).toBeGreaterThan(1);
    for (const line of words.getClientRects()) {
      expect(line.left).toBeGreaterThanOrEqual(chip.left - 0.5);
      expect(line.right).toBeLessThanOrEqual(chip.right + 0.5);
    }
    const columns = [...root.querySelectorAll<HTMLElement>(".parts > .part")].map((part) => {
      const box = part.getBoundingClientRect();
      return [box.left, box.right];
    });
    expect(new Set(columns.map(([left]) => left)).size).toBe(1);
    expect(new Set(columns.map(([, right]) => right)).size).toBe(1);
    expectNothingCutOrScrolling(root);
  });
});
