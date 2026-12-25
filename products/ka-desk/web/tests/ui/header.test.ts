import { afterEach, describe, expect, it } from "vitest";
import { userEvent } from "vitest/browser";
import "../../src/style.css";
import { buttonLabelled, press } from "./support/dom";
import { CHECKING, CONTROLS, projectViewOf, viewOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";
import { eachBody } from "./support/screens";

afterEach(() => document.body.replaceChildren());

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
});
