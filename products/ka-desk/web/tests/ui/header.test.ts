import { afterEach, describe, expect, it } from "vitest";
import { userEvent } from "vitest/browser";
import "../../src/style.css";
import { buttonLabelled, press } from "./support/dom";
import { CHECKING, CONTROLS, projectViewOf, viewOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";
import { eachBody } from "./support/screens";

afterEach(() => document.body.replaceChildren());

// DESIGN.md's colours, as the browser reports them.
const INK = "rgb(21, 23, 26)";
const PAPER = "rgb(251, 251, 246)";
const WHITE = "rgb(255, 255, 255)";
const MUTED = "rgb(77, 82, 88)";
const PRIMARY = "rgb(31, 63, 209)";
const WAITING = "rgb(210, 51, 15)";

/** The corners of an element, each as the browser reports them. */
function corners(style: CSSStyleDeclaration): string[] {
  return [
    style.borderTopLeftRadius,
    style.borderTopRightRadius,
    style.borderBottomRightRadius,
    style.borderBottomLeftRadius,
  ];
}

/** The four sides' border, each as width, style and colour. */
function outlineOf(style: CSSStyleDeclaration): string[] {
  return [
    [style.borderTopWidth, style.borderTopStyle, style.borderTopColor],
    [style.borderRightWidth, style.borderRightStyle, style.borderRightColor],
    [style.borderBottomWidth, style.borderBottomStyle, style.borderBottomColor],
    [style.borderLeftWidth, style.borderLeftStyle, style.borderLeftColor],
  ].map((side) => side.join(" "));
}

/** The padding of an element, top, right, bottom, left. */
function paddingOf(style: CSSStyleDeclaration): string[] {
  return [style.paddingTop, style.paddingRight, style.paddingBottom, style.paddingLeft];
}

/** A plain chip: a white ground, muted words, a pill, 3px by 9px padding, the chip type, the outline. */
function expectPlainChip(chip: Element): void {
  const style = getComputedStyle(chip);
  expect(style.backgroundColor, chip.className).toBe(WHITE);
  expect(style.color, chip.className).toBe(MUTED);
  expect(corners(style), chip.className).toEqual(Array(4).fill("999px"));
  expect(paddingOf(style), chip.className).toEqual(["3px", "9px", "3px", "9px"]);
  expect(style.fontFamily, chip.className).toContain("Inter");
  expect(style.fontSize, chip.className).toBe("12px");
  expect(outlineOf(style), chip.className).toEqual(Array(4).fill(`1.5px solid ${INK}`));
}

function banner(root: HTMLElement): HTMLElement {
  const found = root.querySelector<HTMLElement>(":scope > header");
  if (found === null) throw new Error("no banner");
  return found;
}

function labels(root: HTMLElement): (string | null)[] {
  return [...banner(root).querySelectorAll("button")].map((button) => button.textContent);
}

function pauseControl(root: HTMLElement): HTMLButtonElement {
  const found = buttonLabelled(banner(root), "Pause motion");
  if (found === null) throw new Error("no pause control");
  return found;
}

/** The words standing beside the control, in the order they are read. */
function motionWords(root: HTMLElement): (string | null)[] {
  return [...banner(root).querySelectorAll(".motion-word")].map((word) => word.textContent);
}

describe("the pause control", () => {
  it("pause_motion_is_the_headers_last_control_on_every_screen_and_with_the_list_layer_open", () => {
    eachBody((root) => {
      expect(labels(root).at(-1)).toBe("Pause motion");
    });

    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf());
    press(root.querySelector(".header-project-name"));

    expect(root.querySelector(".list-layer")).not.toBeNull();
    expect(labels(root).at(-1)).toBe("Pause motion");
    expect(pauseControl(root).closest("[inert]")).toBeNull();
    press(pauseControl(root));
    expect(pauseControl(root).getAttribute("aria-pressed")).toBe("true");
  });

  it("a_press_enter_or_space_toggles_it_and_aria_pressed_follows", async () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(CHECKING));
    const control = pauseControl(root);
    expect(control.getAttribute("aria-pressed")).toBe("false");

    press(control);
    expect(control.getAttribute("aria-pressed")).toBe("true");
    await userEvent.keyboard("{Enter}");
    expect(control.getAttribute("aria-pressed")).toBe("false");
    await userEvent.keyboard(" ");
    expect(control.getAttribute("aria-pressed")).toBe("true");

    const { width, height } = control.getBoundingClientRect();
    expect(width).toBeGreaterThanOrEqual(44);
    expect(height).toBeGreaterThanOrEqual(44);
  });

  it("motion_paused_and_motion_reduced_stand_beside_it_while_each_holds_and_both_when_both_do", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(CHECKING, { reduced_motion: false }));
    expect(motionWords(root)).toEqual([]);

    press(pauseControl(root));
    expect(motionWords(root)).toEqual([CONTROLS.motion_paused]);

    renderer.draw(viewOf(CHECKING, { revision: 2, reduced_motion: true }));
    expect(motionWords(root)).toEqual([CONTROLS.motion_paused, CONTROLS.motion_reduced]);

    press(pauseControl(root));
    expect(motionWords(root)).toEqual([CONTROLS.motion_reduced]);
  });

  it("its_label_comes_from_the_view", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(viewOf(CHECKING, { controls: { ...CONTROLS, pause_motion: "Hold still" } }));
    expect(labels(root)).toEqual(["Hold still"]);

    renderer.draw(viewOf(CHECKING, { revision: 2 }));
    expect(labels(root)).toEqual(["Pause motion"]);
  });

  it("a_pause_set_on_one_screen_holds_on_the_next", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(CHECKING, { reduced_motion: false }));
    const control = press(pauseControl(root));

    renderer.draw(projectViewOf({}, { revision: 2, reduced_motion: false }));

    expect(pauseControl(root)).toBe(control);
    expect(control.getAttribute("aria-pressed")).toBe("true");
    expect(document.getAnimations()).toEqual([]);
  });
});

describe("the header", () => {
  it("the_header_draws_its_two_buttons_only_on_the_project_view", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(viewOf(CHECKING));
    expect(labels(root)).toEqual(["Pause motion"]);

    renderer.draw(projectViewOf({ old: "Old: read 12 s ago" }, { revision: 2 }));
    const buttons = [...banner(root).querySelectorAll("button")];
    expect(buttons.map((button) => button.textContent)).toEqual([
      "alpha",
      "tracker18",
      "Pause motion",
    ]);
    expect(banner(root).querySelector(".header-state")?.textContent).toBe("Walk running");
    expect(banner(root).querySelector(".header-old")?.textContent).toBe("Old: read 12 s ago");
    expect(banner(root).querySelector("h1")?.textContent).toBe("KensaiApp");

    renderer.draw(viewOf(CHECKING, { revision: 3 }));
    expect(labels(root)).toEqual(["Pause motion"]);
    expect(banner(root).querySelector(".header-state")).toBeNull();
  });

  it("the_state_has_no_old_mark_while_the_view_gives_none", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(projectViewOf());

    expect(banner(root).querySelector(".header-old")).toBeNull();
  });

  it("a_newer_view_keeps_the_two_buttons_and_takes_the_new_words", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf());
    const [instance] = banner(root).querySelectorAll("button");
    instance?.focus();

    renderer.draw(projectViewOf({ state: "State cannot be shown yet" }, { revision: 2 }));

    expect(banner(root).querySelector("button")).toBe(instance);
    expect(document.activeElement).toBe(instance);
    expect(banner(root).querySelector(".header-state")?.textContent).toBe(
      "State cannot be shown yet",
    );
  });

  it("the_state_element_carries_the_kind_the_view_gives", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(projectViewOf({ state: "Walk running", state_kind: "walk_running" }));
    expect(banner(root).querySelector(".header-state")?.getAttribute("data-kind")).toBe(
      "walk_running",
    );
    expect(banner(root).querySelector(".header-state")?.textContent).toBe("Walk running");

    renderer.draw(
      projectViewOf({ state: "State cannot be shown yet", state_kind: "other" }, { revision: 2 }),
    );
    expect(banner(root).querySelector(".header-state")?.getAttribute("data-kind")).toBe("other");
    expect(banner(root).querySelector(".header-state")?.textContent).toBe(
      "State cannot be shown yet",
    );
  });

  it("a_newer_view_with_another_kind_changes_the_kind_in_place", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf({ state_kind: "other" }));
    const state = banner(root).querySelector(".header-state");

    renderer.draw(projectViewOf({ state_kind: "waiting_count" }, { revision: 2 }));

    expect(banner(root).querySelector(".header-state")).toBe(state);
    expect(state?.getAttribute("data-kind")).toBe("waiting_count");
  });

  it("the_product_name_stands_on_the_paper_header_mark_plate_on_every_screen", () => {
    eachBody((root) => {
      const name = banner(root).querySelector<HTMLElement>("h1");
      expect(name?.textContent).toBe("KensaiApp");
      const style = getComputedStyle(name as HTMLElement);
      expect(style.fontFamily).toContain("Space Grotesk");
      expect([style.fontSize, style.fontWeight, style.lineHeight]).toEqual([
        "18px",
        "700",
        "21.6px",
      ]);
      expect([style.backgroundColor, style.color]).toEqual([PAPER, INK]);
      expect(corners(style)).toEqual(Array(4).fill("9px"));
      expect(paddingOf(style)).toEqual(["9px", "14px", "9px", "14px"]);
      expect(outlineOf(style)).toEqual(Array(4).fill(`1.5px solid ${INK}`));
      expect((name as HTMLElement).getBoundingClientRect().width).toBeLessThan(
        banner(root).getBoundingClientRect().width,
      );
    });
  });

  it("the_header_buttons_stay_ordinary_buttons_and_the_open_project_keeps_the_3px_shadow", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf());
    const buttons = [...banner(root).querySelectorAll("button")];
    expect(buttons).toHaveLength(3);
    for (const button of buttons) {
      const style = getComputedStyle(button);
      expect([style.backgroundColor, style.color], button.className).toEqual([PAPER, INK]);
      expect(outlineOf(style), button.className).toEqual(Array(4).fill(`1.5px solid ${INK}`));
      expect(corners(style), button.className).toEqual(Array(4).fill("9px"));
      expect(style.boxShadow, button.className).toBe(`${INK} 3px 3px 0px 0px`);
      const { width, height } = button.getBoundingClientRect();
      expect(width, button.className).toBeGreaterThanOrEqual(44);
      expect(height, button.className).toBeGreaterThanOrEqual(44);
    }
  });

  it("the_old_mark_stands_on_a_plain_chip_after_the_change_mark", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(
      projectViewOf({
        old: "Old: read 12 s ago",
        state_mark: { key: "mark-1", text: "Updated · just now" },
      }),
    );
    const old = banner(root).querySelector(".header-old") as HTMLElement;
    expectPlainChip(old);
    expect(old.previousElementSibling?.className).toBe("header-mark");
  });

  it("motion_paused_and_reduced_each_stand_on_a_plain_chip_before_the_pause_control", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(CHECKING, { reduced_motion: true }));
    press(pauseControl(root));

    const words = [...banner(root).querySelectorAll(".motion-word")];
    expect(words.map((word) => word.textContent)).toEqual([
      CONTROLS.motion_paused,
      CONTROLS.motion_reduced,
    ]);
    for (const word of words) expectPlainChip(word);
    const [last] = [...banner(root).querySelectorAll(".header-motion > *")].slice(-1);
    expect(last).toBe(pauseControl(root));
  });

  it.each([
    ["walk_running", "Walk running", PRIMARY, WHITE, "600"],
    ["waiting_count", "1 waiting on you", WAITING, WHITE, "600"],
    ["other", "State cannot be shown yet", WHITE, INK, "400"],
    ["other", "Resting", WHITE, INK, "400"],
    ["other", "No journey yet", WHITE, INK, "400"],
    ["other", "Not read yet", WHITE, INK, "400"],
  ] as const)(
    "the_state_chip_takes_its_look_from_the_kind_the_view_gives: %s, %s",
    (kind, words, ground, ink, weight) => {
      const { root, renderer } = mountRenderer();
      renderer.draw(projectViewOf({ state: words, state_kind: kind }));

      const chip = banner(root).querySelector(".header-state") as HTMLElement;
      const style = getComputedStyle(chip);
      expect(chip.textContent).toBe(words);
      expect([style.backgroundColor, style.color, style.fontWeight]).toEqual([ground, ink, weight]);
      expect(corners(style)).toEqual(Array(4).fill("999px"));
      expect(paddingOf(style)).toEqual(["3px", "9px", "3px", "9px"]);
      expect([style.fontFamily.includes("Inter"), style.fontSize]).toEqual([true, "12px"]);
      expect(outlineOf(style)).toEqual(Array(4).fill(`1.5px solid ${INK}`));
    },
  );

  it("a_newer_view_with_another_kind_changes_the_look_in_place", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf({ state: "Walk running", state_kind: "walk_running" }));
    const chip = banner(root).querySelector(".header-state") as HTMLElement;
    expect(getComputedStyle(chip).backgroundColor).toBe(PRIMARY);

    renderer.draw(
      projectViewOf({ state: "1 waiting on you", state_kind: "waiting_count" }, { revision: 2 }),
    );
    expect(banner(root).querySelector(".header-state")).toBe(chip);
    expect(getComputedStyle(chip).backgroundColor).toBe(WAITING);

    renderer.draw(projectViewOf({ state: "Resting", state_kind: "other" }, { revision: 3 }));
    expect(getComputedStyle(chip).backgroundColor).toBe(WHITE);
  });
});
