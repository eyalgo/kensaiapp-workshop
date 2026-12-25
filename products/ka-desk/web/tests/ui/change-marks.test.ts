/** Layer 4: where the page draws a change mark the view gives, and when it moves. */

import { afterEach, describe, expect, it } from "vitest";
import "../../src/style.css";
import type { Line, Mark, Part, View } from "../../src/bridge";
import { buttonLabelled, elementIn, press } from "./support/dom";
import {
  CONTROLS,
  PARTS,
  fieldOf,
  partsWithStandingMarks,
  projectViewOf,
  rowOf,
} from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";

afterEach(() => document.body.replaceChildren());

const MOVING = { reduced_motion: false } as const;

function mark(key: string, text = "New · just now"): Mark {
  return { key, text };
}

function line(key: string, text: string, extra: Partial<Line> = {}): Line {
  return { key, text, ...extra };
}

function stands(lines: Line[]): Part[] {
  return [{ key: "stands", heading: "Where it stands", lines }];
}

/** Any key finishes an entrance, as the owner's first input does. */
function firstInput(): void {
  window.dispatchEvent(new KeyboardEvent("keydown", { key: "Shift" }));
}

type ProjectBody = Parameters<typeof projectViewOf>[0];

/** An open project view past its entrance, and a way to hand it each newer body. */
function openedWith(body: ProjectBody, view: Partial<View> = MOVING) {
  const { root, renderer } = mountRenderer();
  renderer.draw(projectViewOf(body, view));
  firstInput();
  let revision = 1;
  const draw = (next: ProjectBody) =>
    renderer.draw(projectViewOf(next, { ...view, revision: ++revision }));
  return { root, draw };
}

/** The same, for a view that differs only in its parts. */
function opened(parts: Part[], view: Partial<View> = MOVING) {
  const { root, draw } = openedWith({ parts }, view);
  return { root, draw: (next: Part[]) => draw({ parts: next }) };
}

function itemReading(root: HTMLElement, text: string): HTMLElement {
  const found = [...root.querySelectorAll<HTMLElement>(".line")].find(
    (item) => item.querySelector(":scope > .line-text")?.textContent === text,
  );
  if (found === undefined) throw new Error(`no line ${text}`);
  return found;
}

function markOn(root: HTMLElement, text: string): HTMLElement {
  const found = itemReading(root, text).querySelector<HTMLElement>(":scope > .line-mark");
  if (found === null) throw new Error(`no mark on ${text}`);
  return found;
}

function running(): Animation[] {
  return document.getAnimations().filter((animation) => animation.playState === "running");
}

function finishAll(element: Element): void {
  for (const animation of element.getAnimations()) animation.finish();
}

describe("where a line's mark sits", () => {
  it("a_mark_sits_in_its_lines_own_item_after_the_words_outside_the_nested_list_and_every_button", () => {
    const { root } = opened(
      stands([
        line("a", "A station", {
          mark: mark("mark-1"),
          old: "Old: read 12 s ago",
          path: "/work/a",
          lines: [line("a:n", "A nested line")],
        }),
      ]),
    );

    const item = itemReading(root, "A station");
    expect([...item.children].map((child) => child.className)).toEqual([
      "line-text",
      "line-mark",
      "line-old",
      "path-line",
      "lines",
    ]);
    const drawn = markOn(root, "A station");
    expect(drawn.textContent).toBe("New · just now");
    expect(drawn.closest("button")).toBeNull();
  });

  it("the_page_draws_no_mark_the_view_does_not_give_when_a_lines_words_differ", () => {
    const { root, draw } = opened(stands([line("a", "Step: plan")]));

    draw(stands([line("a", "Step: review")]));

    expect(itemReading(root, "Step: review")).toBeDefined();
    expect(root.querySelector(".line-mark")).toBeNull();
  });

  it("a_mark_the_view_no_longer_gives_is_removed", () => {
    const { root, draw } = opened(stands([line("a", "A station", { mark: mark("mark-1") })]));

    draw(stands([line("a", "A station")]));

    expect(root.querySelector(".line-mark")).toBeNull();
  });

  it("a_marks_words_are_drawn_as_text", () => {
    const markup = "<img src=x onerror=alert(1)>";
    const { root } = opened(stands([line("a", "A station", { mark: mark("mark-1", markup) })]));

    expect(markOn(root, "A station").textContent).toBe(markup);
    expect(root.querySelector("img")).toBeNull();
  });

  it("no_mark_sits_inside_a_live_region", () => {
    const { root, draw } = opened(stands([line("a", "A station")]));

    draw(
      stands([
        line("a", "A station", {
          mark: mark("mark-1"),
          lines: [line("a:n", "A nested line", { mark: mark("mark-2") })],
        }),
      ]),
    );

    const marks = [...root.querySelectorAll(".line-mark")];
    expect(marks).toHaveLength(2);
    for (const each of marks) {
      expect(each.closest("[role=status], [role=alert], [aria-live]")).toBeNull();
    }
  });
});

describe("when a line's mark moves", () => {
  it("a_newly_given_mark_rises_once_and_the_lines_words_do_not_move", () => {
    const { root, draw } = opened(stands([line("a", "Step: plan")]));
    const marked = stands([line("a", "Step: review", { mark: mark("mark-1") })]);

    draw(marked);

    const item = itemReading(root, "Step: review");
    const words = item.querySelector(":scope > .line-text") as HTMLElement;
    const drawn = markOn(root, "Step: review");
    const [rise, ...others] = drawn.getAnimations();
    expect(others).toEqual([]);
    const effect = rise?.effect as KeyframeEffect;
    expect(effect.getTiming().duration).toBe(240);
    expect(effect.getTiming().iterations).toBe(1);
    expect(effect.getKeyframes()[0]?.["translate"]).toBe("0px 8px");
    expect(drawn.textContent).toBe("New · just now");
    expect(item.getAnimations()).toEqual([]);
    expect(words.getAnimations()).toEqual([]);
    const during = words.getBoundingClientRect().toJSON() as unknown;
    draw(marked);
    expect(drawn.getAnimations()).toEqual([rise]);
    rise?.finish();
    expect(words.getBoundingClientRect().toJSON()).toEqual(during);
  });

  it("a_newer_age_keeps_the_marks_node_and_starts_nothing", () => {
    const { root, draw } = opened(stands([line("a", "A station")]));
    draw(stands([line("a", "A station", { mark: mark("mark-1") })]));
    const before = markOn(root, "A station");
    finishAll(before);

    draw(stands([line("a", "A station", { mark: mark("mark-1", "New · 2 min ago") })]));

    expect(markOn(root, "A station")).toBe(before);
    expect(before.textContent).toBe("New · 2 min ago");
    expect(before.getAnimations()).toEqual([]);
  });

  it("a_replaced_key_rises_again", () => {
    const { root, draw } = opened(stands([line("a", "Step: plan")]));
    draw(stands([line("a", "Step: review", { mark: mark("mark-1") })]));
    finishAll(markOn(root, "Step: review"));

    draw(stands([line("a", "Step: close", { mark: mark("mark-2", "Updated · just now") })]));

    expect(markOn(root, "Step: close").getAnimations()).toHaveLength(1);
  });

  it("a_mark_on_a_parts_first_draw_does_not_rise", () => {
    const [first, added] = [PARTS[1] as Part, PARTS[4] as Part];
    const { root, draw } = opened([first]);

    draw([first, { ...added, lines: [line("d1", "80 stations", { mark: mark("mark-1") })] }]);

    expect(markOn(root, "80 stations").getAnimations()).toEqual([]);
  });

  it("a_mark_on_a_line_nested_under_a_newly_nested_list_rises", () => {
    const { root, draw } = opened(stands([line("a", "A change")]));

    draw(
      stands([
        line("a", "A change", {
          lines: [line("a:n", "Step: review", { mark: mark("mark-1") })],
        }),
      ]),
    );

    expect(markOn(root, "Step: review").getAnimations()).toHaveLength(1);
  });

  it("a_mark_given_while_its_panel_is_still_entering_arrives_with_the_panel", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf({ parts: stands([line("a", "Step: plan")]) }, MOVING));

    renderer.draw(
      projectViewOf(
        { parts: stands([line("a", "Step: review", { mark: mark("mark-1") })]) },
        { ...MOVING, revision: 2 },
      ),
    );
    expect(markOn(root, "Step: review").getAnimations()).toEqual([]);

    firstInput();
    renderer.draw(
      projectViewOf(
        { parts: stands([line("a", "Step: close", { mark: mark("mark-2") })]) },
        { ...MOVING, revision: 3 },
      ),
    );
    expect(markOn(root, "Step: close").getAnimations()).toHaveLength(1);
  });

  it("a_no_longer_given_line_that_appears_or_is_replaced_rises_once", () => {
    const gone = (key: string, age: string): Line =>
      line(key, `Something shown here before is no longer given · ${age}`, { marks_change: true });
    const { root, draw } = opened(stands([line("a", "Open station: Walk it")]));

    draw(stands([line("b", "No station is open."), gone("changed-gone-1", "just now")]));
    const first = itemReading(root, "Something shown here before is no longer given · just now");
    expect(first.getAnimations()).toHaveLength(1);
    finishAll(first);

    draw(stands([line("b", "No station is open."), gone("changed-gone-1", "1 min ago")]));
    expect(first.getAnimations()).toEqual([]);

    draw(stands([line("c", "Open station: Lantern"), gone("changed-gone-2", "just now")]));
    const replaced = itemReading(root, "Something shown here before is no longer given · just now");
    expect(replaced).not.toBe(first);
    expect(replaced.getAnimations()).toHaveLength(1);
  });

  it("a_standing_mark_that_moves_to_another_line_does_not_rise_again", () => {
    const { root, draw } = opened(stands([line("open-0", "First station")]));
    draw(stands([line("open-0", "First station", { mark: mark("mark-1") })]));
    finishAll(markOn(root, "First station"));

    draw(
      stands([
        line("open-0", "Inserted station", { mark: mark("mark-2") }),
        line("open-1", "First station", { mark: mark("mark-1") }),
      ]),
    );

    expect(markOn(root, "Inserted station").getAnimations()).toHaveLength(1);
    expect(markOn(root, "First station").getAnimations()).toEqual([]);
  });
});

describe("a mark while motion is stopped", () => {
  it("with_motion_paused_a_new_mark_shows_its_words_and_nothing_animates", () => {
    const { root, draw } = opened(stands([line("a", "A station")]));
    press(buttonLabelled(root, "Pause motion"));

    draw(stands([line("a", "A station", { mark: mark("mark-1") })]));

    expect(markOn(root, "A station").textContent).toBe("New · just now");
    expect(running()).toEqual([]);
  });

  it("with_reduced_motion_a_new_mark_shows_its_words_and_nothing_animates", () => {
    const { root, draw } = opened(stands([line("a", "A station")]), { reduced_motion: true });

    draw(stands([line("a", "A station", { mark: mark("mark-1") })]));

    expect(markOn(root, "A station").textContent).toBe("New · just now");
    expect(running()).toEqual([]);
  });
});

describe("a mark and focus", () => {
  it("a_mark_appearing_moves_no_focus_and_a_focused_line_that_gains_one_keeps_it", () => {
    const first = line("a", "A station", { path: "/work/a" });
    const second = line("b", "Another station");
    const { root, draw } = opened(stands([first, second]));
    const item = itemReading(root, "Another station");
    item.focus();

    draw(stands([{ ...first, mark: mark("mark-1") }, second]));
    expect(document.activeElement).toBe(item);

    draw(
      stands([
        { ...first, mark: mark("mark-1") },
        { ...second, mark: mark("mark-2") },
      ]),
    );
    expect(document.activeElement).toBe(item);

    const copy = buttonLabelled(root, "Copy path");
    copy?.focus();
    draw(stands([{ ...first, mark: mark("mark-3") }, second]));
    expect(document.activeElement).toBe(copy);
  });
});

const RUNNING = { state: "Walk running" } as const;
const CHANGED = {
  state: "State cannot be shown yet",
  state_mark: mark("mark-1", "Updated · just now"),
} as const;

function headerMark(root: HTMLElement): HTMLElement {
  const found = root.querySelector<HTMLElement>(".header-mark");
  if (found === null) throw new Error("no header mark");
  return found;
}

function headerClasses(root: HTMLElement): string[] {
  return [...(root.querySelector(".header-project")?.children ?? [])].map(
    (child) => child.className,
  );
}

describe("where the header's mark sits", () => {
  it("the_header_mark_sits_after_the_state_words_and_before_old", () => {
    const { root } = openedWith({ ...CHANGED, old: "Old: read 12 s ago" });

    expect(headerClasses(root)).toEqual([
      "header-instance",
      "header-project-name",
      "header-state",
      "header-mark",
      "header-old",
    ]);
    expect(headerMark(root).textContent).toBe("Updated · just now");
    expect(headerMark(root).closest("button")).toBeNull();
    expect(headerMark(root).closest("[role=status], [role=alert], [aria-live]")).toBeNull();
  });

  it("the_header_mark_stays_before_old_when_old_was_drawn_first", () => {
    const { root, draw } = openedWith({ ...RUNNING, old: "Old: read 12 s ago" });

    draw({ ...CHANGED, old: "Old: read 13 s ago" });

    expect(headerClasses(root).slice(2)).toEqual(["header-state", "header-mark", "header-old"]);
  });

  it("a_header_mark_the_view_no_longer_gives_is_removed", () => {
    const { root, draw } = openedWith(CHANGED);

    draw(RUNNING);

    expect(root.querySelector(".header-mark")).toBeNull();
  });
});

describe("when the header's mark moves", () => {
  it("a_new_header_mark_rises_once_and_the_state_words_do_not_move", () => {
    const { root, draw } = openedWith(RUNNING);

    draw(CHANGED);

    const drawn = headerMark(root);
    const words = root.querySelector(".header-state") as HTMLElement;
    const [rise, ...others] = drawn.getAnimations();
    expect(others).toEqual([]);
    const effect = rise?.effect as KeyframeEffect;
    expect(effect.getTiming().duration).toBe(240);
    expect(effect.getKeyframes()[0]?.["translate"]).toBe("0px 8px");
    expect(words.getAnimations()).toEqual([]);
    const during = words.getBoundingClientRect().toJSON() as unknown;
    draw(CHANGED);
    expect(drawn.getAnimations()).toEqual([rise]);
    rise?.finish();
    expect(words.getBoundingClientRect().toJSON()).toEqual(during);
  });

  it("a_newer_age_starts_nothing_on_the_header_mark_and_a_replaced_key_rises_again", () => {
    const { root, draw } = openedWith(RUNNING);
    draw(CHANGED);
    const drawn = headerMark(root);
    finishAll(drawn);

    draw({ ...CHANGED, state_mark: mark("mark-1", "Updated · 2 min ago") });
    expect(headerMark(root)).toBe(drawn);
    expect(drawn.textContent).toBe("Updated · 2 min ago");
    expect(drawn.getAnimations()).toEqual([]);

    draw({ ...RUNNING, state_mark: mark("mark-2", "Updated · just now") });
    expect(headerMark(root).getAnimations()).toHaveLength(1);
  });

  it("a_header_mark_on_the_first_draw_of_the_controls_does_not_rise", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([], MOVING));
    firstInput();

    renderer.draw(projectViewOf(CHANGED, { ...MOVING, revision: 2 }));

    expect(headerMark(root).getAnimations()).toEqual([]);
  });

  it("with_motion_paused_a_new_header_mark_shows_its_words_and_nothing_animates", () => {
    const { root, draw } = openedWith(RUNNING);
    press(buttonLabelled(root, "Pause motion"));

    draw(CHANGED);

    expect(headerMark(root).textContent).toBe("Updated · just now");
    expect(running()).toEqual([]);
    const chip = getComputedStyle(headerMark(root));
    expect([chip.backgroundColor, chip.borderTopWidth, chip.borderTopStyle]).toEqual([
      "rgb(255, 255, 255)",
      "1.5px",
      "solid",
    ]);
  });

  it("the_header_mark_stands_on_its_own_plain_chip_and_the_rise_moves_the_chip_with_its_words", () => {
    const { root, draw } = openedWith(RUNNING);

    draw(CHANGED);

    const chip = headerMark(root);
    const style = getComputedStyle(chip);
    expect([style.backgroundColor, style.borderTopWidth, style.borderTopStyle]).toEqual([
      "rgb(255, 255, 255)",
      "1.5px",
      "solid",
    ]);
    const state = elementIn(root, ".header-state");
    expect(state.getAnimations()).toEqual([]);
    const [rise, ...others] = chip.getAnimations();
    expect(others).toEqual([]);
    if (rise === undefined) throw new Error("the header mark did not rise");
    expect(rise.effect instanceof KeyframeEffect && rise.effect.target).toBe(chip);
    rise.pause();
    for (const at of [0, 120, 240]) {
      rise.currentTime = at;
      const words = document.createRange();
      words.selectNodeContents(chip);
      const inside = words.getBoundingClientRect();
      const box = chip.getBoundingClientRect();
      expect(inside.left, `at ${at}`).toBeGreaterThanOrEqual(box.left - 0.5);
      expect(inside.right, `at ${at}`).toBeLessThanOrEqual(box.right + 0.5);
      expect(inside.top, `at ${at}`).toBeGreaterThanOrEqual(box.top - 0.5);
      expect(inside.bottom, `at ${at}`).toBeLessThanOrEqual(box.bottom + 0.5);
    }
    rise.finish();
  });

  it("with_reduced_motion_a_new_header_mark_shows_its_words_without_animation", () => {
    const { root, draw } = openedWith(RUNNING, { reduced_motion: true });

    draw(CHANGED);

    expect(headerMark(root).textContent).toBe("Updated · just now");
    expect(running()).toEqual([]);
  });

  it("an_age_update_during_the_header_rise_keeps_its_original_animation", () => {
    const { root, draw } = openedWith(RUNNING);
    draw(CHANGED);
    const drawn = headerMark(root);
    const [rise] = drawn.getAnimations();
    expect(rise).toBeDefined();
    if (rise === undefined) throw new Error("the header mark did not rise");
    rise.pause();
    rise.currentTime = 120;

    draw({ ...CHANGED, state_mark: mark("mark-1", "Updated · 1 min ago") });

    expect(headerMark(root)).toBe(drawn);
    expect(drawn.textContent).toBe("Updated · 1 min ago");
    expect(drawn.getAnimations()).toEqual([rise]);
    expect(rise.currentTime).toBe(120);
    expect((rise.effect as KeyframeEffect).getTiming().duration).toBe(240);
    rise.finish();
    expect(drawn.getAnimations()).toEqual([]);
  });
});

describe("when the header draws a mark it already drew", () => {
  const WITHDRAWN = { state: "State cannot be shown yet" } as const;
  const standing = (key: string, text: string) => ({ ...WITHDRAWN, state_mark: mark(key, text) });

  it("a_header_mark_drawn_again_after_a_lost_server_has_no_animation", () => {
    const { root, draw } = openedWith(RUNNING);
    draw(standing("mark-3", "Updated · just now"));
    finishAll(headerMark(root));

    draw({ ...RUNNING, lost: "Journey server for alpha cannot be reached." });
    expect(root.querySelector(".header-mark")).toBeNull();
    draw(standing("mark-3", "Updated · 3 min ago"));

    expect(headerMark(root).textContent).toBe("Updated · 3 min ago");
    expect(headerMark(root).getAnimations()).toEqual([]);
    draw(standing("mark-4", "Updated · just now"));
    expect(headerMark(root).getAnimations()).toHaveLength(1);
  });

  it("a_header_mark_drawn_again_in_a_view_with_a_new_open_serial_has_no_animation", () => {
    const { root, draw } = openedWith(RUNNING);
    draw(standing("mark-3", "Updated · just now"));
    finishAll(headerMark(root));

    draw({ ...standing("mark-3", "Updated · 1 min ago"), open_serial: 2 });

    expect(headerMark(root).textContent).toBe("Updated · 1 min ago");
    expect(headerMark(root).getAnimations()).toEqual([]);
  });

  it("a_header_mark_drawn_again_after_a_view_with_no_mark_and_a_new_open_serial_has_no_animation", () => {
    const { root, draw } = openedWith(RUNNING);
    draw(standing("mark-3", "Updated · just now"));
    finishAll(headerMark(root));
    draw({ ...RUNNING, open_serial: 2 });

    draw({ ...standing("mark-3", "Updated · 1 min ago"), open_serial: 2 });

    expect(headerMark(root).textContent).toBe("Updated · 1 min ago");
    expect(headerMark(root).getAnimations()).toEqual([]);
  });

  it("a_withdrawal_style_mark_in_place_of_updated_rises_once_for_240_ms_and_the_state_words_do_not_move", () => {
    const { root, draw } = openedWith(standing("mark-1", "Updated · just now"));
    const words = root.querySelector(".header-state") as HTMLElement;

    draw(standing("mark-2", "Withdrawn · just now"));

    const drawn = headerMark(root);
    const [rise, ...others] = drawn.getAnimations();
    expect(others).toEqual([]);
    const effect = rise?.effect as KeyframeEffect;
    expect(effect.getTiming().duration).toBe(240);
    expect(effect.getKeyframes()[0]?.["translate"]).toBe("0px 8px");
    expect(words.getAnimations()).toEqual([]);
    draw(standing("mark-2", "Withdrawn · 1 min ago"));
    expect(drawn.getAnimations()).toEqual([rise]);
    if (rise === undefined) throw new Error("the header mark did not rise");
    rise.pause();
    rise.currentTime = 120;
    draw(standing("mark-2", "Withdrawn · 2 min ago"));
    expect(drawn.getAnimations()).toEqual([rise]);
    expect(rise.currentTime).toBe(120);
  });

  it.each([
    ["pause", MOVING],
    ["reduced motion", { reduced_motion: true }],
  ])(
    "a_return_style_mark_shows_its_words_and_nothing_runs_while_motion_is_stopped (%s)",
    (kind, view) => {
      const { root, draw } = openedWith(standing("mark-1", "Updated · just now"), view);
      if (kind === "pause") press(buttonLabelled(root, CONTROLS.pause_motion));

      draw({ ...RUNNING, state_mark: mark("mark-2", "Back · just now") });

      expect(headerMark(root).textContent).toBe("Back · just now");
      expect(running()).toEqual([]);
    },
  );

  it("a_header_mark_that_rises_moves_no_control_and_keeps_focus_and_typed_text", () => {
    const row = rowOf("alpha", { field: fieldOf() });
    const { root, draw } = openedWith({ ...RUNNING, list: [row] });
    draw({ ...standing("mark-1", "Updated · just now"), list: [row] });
    const pause = buttonLabelled(root, CONTROLS.pause_motion);
    press(pause);
    expect(pause?.getAttribute("aria-pressed")).toBe("true");
    expect(document.activeElement).toBe(pause);
    const ring = getComputedStyle(pause as HTMLElement);
    expect([ring.outlineWidth, ring.outlineOffset]).toEqual(["3px", "2px"]);
    expect(ring.boxShadow).toContain("0px 0px 0px 2px");
    expect(ring.transitionDuration).toBe("0s");
    press(pause);

    press(root.querySelector(":scope > header .header-project button"));
    const input = root.querySelector<HTMLInputElement>(".list-layer input");
    if (input === null) throw new Error("no field");
    input.focus();
    input.value = "a half-typed name";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    document.body.dataset["sentinel"] = "kept";
    const scrolled = document.scrollingElement?.scrollTop;

    draw({ ...standing("mark-2", "Withdrawn · just now"), list: [row] });

    expect(headerMark(root).getAnimations()).toHaveLength(1);
    expect(root.querySelector(".list-layer input")).toBe(input);
    expect(input.value).toBe("a half-typed name");
    expect(document.activeElement).toBe(input);
    expect(document.scrollingElement?.scrollTop).toBe(scrolled);
    expect(headerMark(root).closest("[role=status], [role=alert], [aria-live]")).toBeNull();
    expect(document.body.dataset["sentinel"]).toBe("kept");
  });

  it("a_view_with_other_state_words_and_no_state_mark_draws_no_header_mark_and_runs_nothing", () => {
    const { root, draw } = openedWith(standing("mark-1", "Updated · just now"));
    finishAll(headerMark(root));

    draw({ state: "Walk running" });

    expect(root.querySelector(".header-mark")).toBeNull();
    expect(root.querySelector("header")?.getAnimations({ subtree: true })).toEqual([]);
  });
});

it("a_same_project_success_and_age_only_view_start_no_new_rise_for_a_standing_mark", () => {
  const { root, draw } = openedWith({ parts: partsWithStandingMarks() });
  const first = partsWithStandingMarks();
  const marked = first.map((part) =>
    part.key === "stands"
      ? { ...part, lines: part.lines.map((each) => ({ ...each, mark: mark("mark-13") })) }
      : part,
  );
  draw({ parts: marked });
  const station = markOn(root, "Open station: Two");
  expect(station.getAnimations()).toHaveLength(1);
  finishAll(station);
  const removal = itemReading(root, "Something shown here before is no longer given · 4 min ago");
  const words = itemReading(root, "Open station: Two").querySelector(".line-text") as HTMLElement;
  const before = words.getBoundingClientRect().toJSON() as unknown;
  draw({ parts: marked, open_serial: 2 });
  expect(markOn(root, "Open station: Two")).toBe(station);
  expect(station.getAnimations()).toEqual([]);
  expect(removal.getAnimations()).toEqual([]);
  const aged = partsWithStandingMarks("3 min ago", "5 min ago").map((part) =>
    part.key === "stands"
      ? {
          ...part,
          lines: part.lines.map((each) => ({ ...each, mark: mark("mark-13", "New · 3 min ago") })),
        }
      : part,
  );
  draw({ parts: aged, open_serial: 2 });
  expect(markOn(root, "Open station: Two")).toBe(station);
  expect(station.textContent).toBe("New · 3 min ago");
  expect(itemReading(root, "Something shown here before is no longer given · 5 min ago")).toBe(
    removal,
  );
  expect(station.getAnimations()).toEqual([]);
  expect(removal.getAnimations()).toEqual([]);
  expect(words.getAnimations()).toEqual([]);
  expect(words.getBoundingClientRect().toJSON()).toEqual(before);
});

it("moving_a_standing_stamp_between_positional_lines_keeps_it_still_after_reopening", () => {
  const { root, draw } = openedWith({ parts: stands([line("open-0", "First station")]) });
  const standing = stands([line("open-0", "First station", { mark: mark("mark-1") })]);
  draw({ parts: standing });
  finishAll(markOn(root, "First station"));
  draw({ parts: standing, open_serial: 2 });
  expect(markOn(root, "First station").getAnimations()).toEqual([]);
  draw({
    parts: stands([
      line("open-0", "Inserted station", { mark: mark("mark-2") }),
      line("open-1", "First station", { mark: mark("mark-1", "New · 2 min ago") }),
    ]),
    open_serial: 2,
  });
  expect(markOn(root, "Inserted station").getAnimations()).toHaveLength(1);
  expect(markOn(root, "First station").getAnimations()).toEqual([]);
  expect(markOn(root, "First station").textContent).toBe("New · 2 min ago");
  expect(itemReading(root, "First station").querySelector(".line-text")?.getAnimations()).toEqual(
    [],
  );
});

it.each(["moving", "paused", "reduced"])(
  "independent_marks_keep_their_keys_words_and_ages_%s",
  (mode) => {
    const { root, renderer } = mountRenderer();
    const part = (ageA: string, ageB: string, keyB = "b-1"): Part[] =>
      stands([
        line("a", "A", { mark: mark("a-1", ageA) }),
        line("b", "B", { mark: mark(keyB, ageB) }),
      ]);
    renderer.draw(
      projectViewOf(
        {
          parts: stands([line("a", "A", { mark: mark("a-1", "New · just now") }), line("b", "B")]),
        },
        { reduced_motion: mode === "reduced" },
      ),
    );
    firstInput();
    if (mode === "paused") press(buttonLabelled(root, CONTROLS.pause_motion));
    const active = itemReading(root, "A");
    active.focus();
    const first = markOn(root, "A");
    renderer.draw(
      projectViewOf(
        { parts: part("New · 2 min ago", "Changed · just now") },
        { revision: 2, reduced_motion: mode === "reduced" },
      ),
    );
    const second = markOn(root, "B");
    expect(markOn(root, "A")).toBe(first);
    expect(document.activeElement).toBe(active);
    const standing = part("New · 3 min ago", "Changed · 1 min ago");
    renderer.draw(
      projectViewOf({ parts: standing }, { revision: 3, reduced_motion: mode === "reduced" }),
    );
    expect(markOn(root, "A")).toBe(first);
    expect(markOn(root, "B")).toBe(second);
    expect(first.textContent).toBe("New · 3 min ago");
    expect(second.textContent).toBe("Changed · 1 min ago");
    expect(document.activeElement).toBe(active);
    renderer.draw(
      projectViewOf(
        {
          lost: "Journey server for alpha cannot be reached.",
          parts: stands([line("a", "A"), line("b", "B")]),
        },
        { revision: 4, reduced_motion: mode === "reduced" },
      ),
    );
    expect(root.querySelector(".line-mark")).toBeNull();
    expect(document.activeElement).toBe(active);
    renderer.draw(
      projectViewOf(
        { reading_again: "Reading alpha again.", parts: standing },
        { revision: 5, reduced_motion: mode === "reduced" },
      ),
    );
    expect(markOn(root, "A")).toBe(first);
    expect(markOn(root, "B")).toBe(second);
    expect(first.textContent).toBe("New · 3 min ago");
    expect(second.textContent).toBe("Changed · 1 min ago");
    expect(document.activeElement).toBe(active);
    renderer.draw(
      projectViewOf(
        { parts: part("New · 4 min ago", "Changed · just now", "b-2") },
        { revision: 6, reduced_motion: mode === "reduced" },
      ),
    );
    expect(markOn(root, "A")).toBe(first);
    expect(first.textContent).toBe("New · 4 min ago");
    expect(markOn(root, "B").textContent).toBe("Changed · just now");
    expect(document.activeElement).toBe(active);
    for (const animation of root.getAnimations({ subtree: true })) {
      if (animation.effect?.getTiming().iterations !== Infinity) animation.finish();
    }
    expect(first.textContent).toBe("New · 4 min ago");
    expect(markOn(root, "B").textContent).toBe("Changed · just now");
    expect(root.querySelector(".line-mark[role=status], .line-mark[aria-live]")).toBeNull();
  },
);
