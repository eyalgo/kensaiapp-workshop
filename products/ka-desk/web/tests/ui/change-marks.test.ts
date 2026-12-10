/** Layer 4: where the page draws a change mark the view gives, and when it moves. */

import { afterEach, describe, expect, it } from "vitest";
import "../../src/style.css";
import type { Line, Mark, Part, View } from "../../src/bridge";
import { buttonLabelled, press } from "./support/dom";
import { PARTS, projectViewOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";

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

/** An open project view past its entrance, and a way to hand it each newer view. */
function opened(parts: Part[], view: Partial<View> = MOVING) {
  const { root, renderer } = mountRenderer();
  renderer.draw(projectViewOf({ parts }, view));
  firstInput();
  let revision = 1;
  const draw = (next: Part[]) =>
    renderer.draw(projectViewOf({ parts: next }, { ...view, revision: ++revision }));
  return { root, draw };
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
