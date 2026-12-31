import { afterEach, describe, expect, it } from "vitest";
import type { Line } from "../../src/bridge";
import { createProjectView } from "../../src/view/project-view";
import { buttonLabelled, mount, press, settle } from "./support/dom";
import {
  CORE_CHOOSING,
  PARTS,
  doneLine,
  fieldOf,
  projectBody,
  projectViewOf,
  rowOf,
  viewOf,
} from "./support/fixtures";
import { mountRenderer } from "./support/renderer";

afterEach(() => {
  document.body.replaceChildren();
  delete document.body.dataset["sentinel"];
});

function opened(extra: Parameters<typeof projectBody>[0] = {}) {
  const { surface, bridge, announcer } = mount();
  const panel = createProjectView(surface, projectViewOf(extra));
  if (panel === null) throw new Error("no project view");
  document.body.prepend(panel.element);
  return { panel, bridge, announcer, surface };
}

function partsOf(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(":scope .part")];
}

function line(key: string, text: string, extra: Partial<Line> = {}): Line {
  return { key, text, ...extra };
}

describe("the parts", () => {
  it("four_parts_are_drawn_in_the_given_order_with_nested_lines", () => {
    const { panel } = opened();

    const parts = partsOf(panel.element);
    expect(parts.map((part) => part.querySelector(".part-heading")?.textContent)).toEqual(
      PARTS.map((part) => part.heading),
    );
    expect(parts.map((part) => part.dataset["part"])).toEqual(PARTS.map((part) => part.key));
    const stands = parts[1] as HTMLElement;
    const outer = stands.querySelector<HTMLElement>(
      ':scope > .lines > .line[data-line-key="change"]',
    );
    expect(outer?.querySelector(":scope > .line-text")?.textContent).toBe(
      "Change in flight: first",
    );
    expect(outer?.querySelector(":scope > .lines > .line > .line-text")?.textContent).toBe(
      "Step: specs",
    );
  });

  it("another_body_gets_no_project_view", () => {
    const { surface } = mount();
    expect(createProjectView(surface, viewOf(CORE_CHOOSING))).toBeNull();
  });

  it("each_line_with_a_path_gets_copy_path_and_pressing_it_calls_copy_path_with_the_shown_path", () => {
    const { panel, bridge } = opened();

    const withPath = panel.element.querySelectorAll(".line .path-line");
    expect(withPath).toHaveLength(1);
    expect(withPath[0]?.querySelector("code")?.textContent).toBe("/work/alpha/state/a.json");
    press(buttonLabelled(withPath[0] as HTMLElement, "Copy path"));

    expect(bridge.copyPath).toHaveBeenCalledWith({ shown_path: "/work/alpha/state/a.json" });
    expect(panel.element.querySelectorAll("button")).toHaveLength(1);
  });

  it("an_old_mark_shows_in_words", () => {
    const { panel } = opened({
      parts: [
        {
          key: "stands",
          heading: "Where it stands",
          lines: [line("s", "A station", { old: "Old: read 12 s ago" })],
        },
      ],
    });

    expect(panel.element.querySelector(".line .line-old")?.textContent).toBe("Old: read 12 s ago");
  });

  it("the_body_holds_no_move_control_and_no_textbox", () => {
    const { panel } = opened();

    expect(panel.element.querySelector("input, textarea, [role=textbox]")).toBeNull();
    expect(
      [...panel.element.querySelectorAll("button")].every((b) => b.textContent === "Copy path"),
    ).toBe(true);
  });
});

describe("the live region", () => {
  it("the_lost_line_and_reading_again_are_inside_a_live_region", () => {
    const { panel } = opened();
    const region = panel.element.querySelector<HTMLElement>("[role=status]");
    expect(region).not.toBeNull();
    expect(region?.textContent).toBe("");

    panel.update(
      projectViewOf({ lost: "The server cannot be reached; last read 3 s ago" }, { revision: 2 }),
    );
    expect(region?.querySelector(".lost")?.textContent).toBe(
      "The server cannot be reached; last read 3 s ago",
    );

    panel.update(projectViewOf({ reading_again: "Reading again" }, { revision: 3 }));
    expect(panel.element.querySelector("[role=status]")).toBe(region);
    expect(region?.querySelector(".lost")).toBeNull();
    expect(region?.querySelector(".reading-again")?.textContent).toBe("Reading again");
  });
});

describe("a newer view", () => {
  it("a_newer_view_moves_no_focus_and_a_focused_line_that_goes_hands_focus_to_its_replacement", () => {
    const first = line("a", "First", { path: "/work/a" });
    const second = line("b", "Second", { path: "/work/b" });
    const { panel } = opened({
      parts: [{ key: "stands", heading: "Where it stands", lines: [first, second] }],
    });
    const copyOfFirst = panel.element.querySelector<HTMLElement>(".line button");
    copyOfFirst?.focus();

    panel.update(
      projectViewOf(
        {
          parts: [
            {
              key: "stands",
              heading: "Where it stands",
              lines: [first, { ...second, text: "Second, newer" }],
            },
          ],
        },
        { revision: 2 },
      ),
    );
    expect(document.activeElement).toBe(copyOfFirst);

    panel.update(
      projectViewOf(
        {
          parts: [
            {
              key: "stands",
              heading: "Where it stands",
              lines: [{ ...second, text: "Second, newer" }],
            },
          ],
        },
        { revision: 3 },
      ),
    );
    expect(copyOfFirst?.isConnected).toBe(false);
    const active = document.activeElement;
    expect(active).not.toBe(document.body);
    expect(panel.element.contains(active)).toBe(true);
    expect(active?.closest(".line")?.querySelector(".line-text")?.textContent).toBe(
      "Second, newer",
    );
  });

  it("focus_on_a_line_that_leaves_goes_to_the_line_in_its_place_when_a_gone_line_is_added", () => {
    const seed = line("seed", "No seed is picked.");
    const finish = line("finish", "The finish line can't be shown yet.");
    const stands = (lines: Line[]) => [{ key: "stands" as const, heading: "Stands", lines }];
    const open = line("open-0", "Open station: Walk it", { path: "/work/walk-it" });
    const { panel } = opened({ parts: stands([open, seed, finish]) });
    buttonLabelled(panel.element, "Copy path")?.focus();

    const gone = line("changed-gone-1", "Something is no longer given", { marks_change: true });
    const none = line("no-open", "No station is open.");
    panel.update(projectViewOf({ parts: stands([none, seed, gone, finish]) }, { revision: 2 }));

    expect(document.activeElement?.querySelector(".line-text")?.textContent).toBe(
      "No station is open.",
    );
  });

  it("a_labelled_copied_stays_while_a_newer_view_arrives", async () => {
    const { panel } = opened();
    const button = press(buttonLabelled(panel.element, "Copy path"));
    await settle();
    expect(button.textContent).toBe("Copied");

    panel.update(projectViewOf({ state: "State cannot be shown yet" }, { revision: 2 }));

    expect(panel.element.querySelector(".line button")).toBe(button);
    expect(button.textContent).toBe("Copied");
  });

  it("a_kept_line_keeps_its_node_and_takes_its_new_words", () => {
    const { panel } = opened();
    const before = panel.element.querySelector<HTMLElement>(".line");

    panel.update(
      projectViewOf(
        {
          parts: [{ key: "waits", heading: "Waiting on you", lines: [line("w1", "Newer words")] }],
        },
        { revision: 2 },
      ),
    );

    const after = panel.element.querySelector<HTMLElement>(".line");
    expect(after?.querySelector(".line-text")?.textContent).toBe("Newer words");
    expect(before?.isConnected).toBe(true);
  });
});

it("removing_focus_chooses_successor_then_predecessor_then_reachable_part", () => {
  const a = line("a", "First", { path: "/fixture/a" });
  const b = line("b", "Second", { path: "/fixture/b" });
  const c = line("c", "Third", { path: "/fixture/c" });
  const parts = (lines: Line[]) => [{ key: "stands" as const, heading: "Stands", lines }];
  const { panel } = opened({ parts: parts([a, b, c]) });
  const copies = [...panel.element.querySelectorAll<HTMLButtonElement>("button")];
  copies[1]?.focus();
  panel.update(projectViewOf({ parts: parts([a, c]) }, { revision: 2 }));
  expect(document.activeElement).toBe(copies[2]);
  panel.update(projectViewOf({ parts: parts([a]) }, { revision: 3 }));
  expect(document.activeElement).toBe(copies[0]);
  panel.update(projectViewOf({ parts: parts([]) }, { revision: 4 }));
  expect(document.activeElement).toBe(panel.element.querySelector(".part"));
  expect(document.activeElement).not.toBe(document.body);
});

/** The lines of a reading that stopped or came back (CP-575), as the core hands them. */
const WITHDRAWN = "changed-change-step-withdrawn";
const BACK = "changed-change-step-back";

function reading(key: string, text: string): Line {
  return line(key, text, { marks_change: true });
}

function standsWith(lines: Line[]) {
  return [{ key: "stands" as const, heading: "Where the project stands", lines }];
}

function drawnLine(root: HTMLElement, text: string): HTMLElement {
  const found = [...root.querySelectorAll<HTMLElement>(".line")].find(
    (each) => each.querySelector(":scope > .line-text")?.textContent === text,
  );
  if (found === undefined) throw new Error(`no line ${text}`);
  return found;
}

describe("a reading's line", () => {
  const change = line("change", "Change in flight: first");

  it("a_reading_line_appearing_in_a_newer_view_rises_once_with_its_words_in_the_first_frame_fully_opaque", () => {
    const { panel } = opened({ parts: standsWith([change]) });
    const view = (words: string, revision: number) =>
      projectViewOf({ parts: standsWith([change, reading(WITHDRAWN, words)]) }, { revision });

    panel.update(view("A reading is withdrawn · just now", 2));

    const drawn = drawnLine(panel.element, "A reading is withdrawn · just now");
    const [rise, ...others] = drawn.getAnimations();
    expect(others).toEqual([]);
    if (rise === undefined) throw new Error("the line did not rise");
    expect(rise.playState).toBe("running");
    expect(getComputedStyle(drawn).opacity).toBe("1");
    const frames = (rise.effect as KeyframeEffect).getKeyframes();
    expect(frames.flatMap((frame) => Object.keys(frame))).not.toContain("opacity");

    panel.update(view("A reading is withdrawn · 1 min ago", 3));
    expect(drawnLine(panel.element, "A reading is withdrawn · 1 min ago")).toBe(drawn);
    expect(drawn.getAnimations()).toEqual([rise]);
  });

  it("a_return_replacing_a_withdrawal_rises_again", () => {
    const { panel } = opened({ parts: standsWith([change, reading(WITHDRAWN, "Withdrawn")]) });

    panel.update(
      projectViewOf({ parts: standsWith([change, reading(BACK, "Back again")]) }, { revision: 2 }),
    );

    const back = drawnLine(panel.element, "Back again");
    expect(back.getAnimations()).toHaveLength(1);
    expect(() => drawnLine(panel.element, "Withdrawn")).toThrow();
  });

  it("an_age_only_change_moves_nothing", () => {
    const { panel } = opened({
      parts: standsWith([change, reading(WITHDRAWN, "Gone · just now")]),
    });
    const before = drawnLine(panel.element, "Gone · just now");
    expect(before.getAnimations()).toEqual([]);

    panel.update(
      projectViewOf(
        { parts: standsWith([change, reading(WITHDRAWN, "Gone · 3 min ago")]) },
        { revision: 2 },
      ),
    );

    expect(drawnLine(panel.element, "Gone · 3 min ago")).toBe(before);
    expect(before.getAnimations()).toEqual([]);
  });

  it("a_return_line_drawn_again_after_a_lost_view_shows_its_words_and_has_no_animation", () => {
    const { panel } = opened({ parts: standsWith([change, reading(BACK, "Back · just now")]) });
    panel.update(
      projectViewOf(
        { lost: "Journey server for alpha cannot be reached.", parts: standsWith([change]) },
        { revision: 2 },
      ),
    );
    expect(() => drawnLine(panel.element, "Back · just now")).toThrow();

    panel.update(
      projectViewOf(
        { parts: standsWith([change, reading(BACK, "Back · 3 min ago")]) },
        { revision: 3 },
      ),
    );

    const back = drawnLine(panel.element, "Back · 3 min ago");
    expect(back.getAnimations()).toEqual([]);
    expect(getComputedStyle(back).opacity).toBe("1");
  });

  it("a_new_return_line_after_a_loss_rises_once", () => {
    const { panel } = opened({
      parts: standsWith([change, reading(WITHDRAWN, "Withdrawn · just now")]),
    });
    panel.update(
      projectViewOf(
        { lost: "Journey server for alpha cannot be reached.", parts: standsWith([change]) },
        { revision: 2 },
      ),
    );

    panel.update(
      projectViewOf(
        { parts: standsWith([change, reading(BACK, "Back · just now")]) },
        { revision: 3 },
      ),
    );

    expect(drawnLine(panel.element, "Back · just now").getAnimations()).toHaveLength(1);
  });

  it("a_return_line_drawn_again_in_a_view_with_a_new_open_serial_has_no_animation", () => {
    const { panel } = opened({ parts: standsWith([change, reading(BACK, "Back · just now")]) });

    panel.update(
      projectViewOf(
        { open_serial: 2, parts: standsWith([change, reading(BACK, "Back · 2 min ago")]) },
        { revision: 2 },
      ),
    );

    const back = drawnLine(panel.element, "Back · 2 min ago");
    expect(back.getAnimations()).toEqual([]);
    expect(getComputedStyle(back).opacity).toBe("1");
  });

  it("a_return_line_drawn_again_after_a_lost_view_with_a_new_open_serial_has_no_animation", () => {
    const { panel } = opened({ parts: standsWith([change, reading(BACK, "Back · just now")]) });
    panel.update(
      projectViewOf(
        {
          lost: "Journey server for alpha cannot be reached.",
          open_serial: 2,
          parts: standsWith([change]),
        },
        { revision: 2 },
      ),
    );

    panel.update(
      projectViewOf(
        { open_serial: 2, parts: standsWith([change, reading(BACK, "Back · 1 min ago")]) },
        { revision: 3 },
      ),
    );

    expect(drawnLine(panel.element, "Back · 1 min ago").getAnimations()).toEqual([]);
  });

  it("a_view_100_ms_into_the_rise_that_marks_step_review_neither_restarts_nor_stops_it", () => {
    const step = line("step-0", "Step: plan");
    const { panel } = opened({ parts: standsWith([change, step]) });
    panel.update(
      projectViewOf(
        { parts: standsWith([change, step, reading(BACK, "Back · just now")]) },
        { revision: 2 },
      ),
    );
    const rise = drawnLine(panel.element, "Back · just now").getAnimations()[0];
    if (rise === undefined) throw new Error("the line did not rise");
    rise.pause();
    rise.currentTime = 100;
    rise.play();

    const marked = line("step-0", "Step: review", {
      mark: { key: "mark-2", text: "Updated · just now" },
    });
    panel.update(
      projectViewOf(
        { parts: standsWith([change, marked, reading(BACK, "Back · just now")]) },
        { revision: 3 },
      ),
    );

    expect(drawnLine(panel.element, "Back · just now").getAnimations()).toEqual([rise]);
    expect(rise.playState).toBe("running");
    expect(Number(rise.currentTime)).toBeGreaterThanOrEqual(100);
  });

  it("with_pause_on_a_return_line_appears_at_rest_with_no_animation", () => {
    const { panel, surface } = opened({ parts: standsWith([change]) });
    surface.motion.togglePaused();

    panel.update(
      projectViewOf(
        { parts: standsWith([change, reading(BACK, "Back · just now")]) },
        { revision: 2 },
      ),
    );

    const back = drawnLine(panel.element, "Back · just now");
    expect(back.getAnimations()).toEqual([]);
    expect(getComputedStyle(back).translate).toBe("none");
  });

  it("a_withdrawal_line_appearing_keeps_the_typed_text_and_focus_scrolls_nothing_announces_nothing_and_reloads_nothing", () => {
    const { root, renderer } = mountRenderer();
    const row = rowOf("alpha", { field: fieldOf() });
    renderer.draw(projectViewOf({ list: [row], parts: standsWith([change]) }));
    press(root.querySelector(":scope > header .header-project button"));
    const input = root.querySelector<HTMLInputElement>(".list-layer input");
    if (input === null) throw new Error("no field");
    input.focus();
    input.value = "a half-typed name";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    document.body.dataset["sentinel"] = "kept";
    const scrolled = document.scrollingElement?.scrollTop;
    const spoken = () =>
      [...root.querySelectorAll("[aria-live], [role=status], [role=alert]")]
        .map((region) => region.textContent)
        .join("|");
    const before = spoken();

    renderer.draw(
      projectViewOf(
        { list: [row], parts: standsWith([change, reading(WITHDRAWN, "Withdrawn · just now")]) },
        { revision: 2 },
      ),
    );

    expect(drawnLine(root, "Withdrawn · just now")).toBeDefined();
    expect(root.querySelector(".list-layer input")).toBe(input);
    expect(input.value).toBe("a half-typed name");
    expect(document.activeElement).toBe(input);
    expect(document.scrollingElement?.scrollTop).toBe(scrolled);
    expect(spoken()).toBe(before);
    expect(document.body.dataset["sentinel"]).toBe("kept");
  });
});

describe("a step line's state word", () => {
  const withSteps = (...steps: Line[]) =>
    standsWith([line("change", "Change in flight: first", { lines: steps })]);

  it("a_line_with_a_done_state_draws_the_word_in_its_own_element_beside_the_words_and_before_the_mark", () => {
    const marked = doneLine("step-0", "Step: plan", {
      mark: { key: "mark-1", text: "Updated · just now" },
    });
    const { panel } = opened({ parts: withSteps(marked) });

    const row = drawnLine(panel.element, "Step: plan");
    const state = row.querySelector<HTMLElement>(":scope > .line-state");
    expect(state?.textContent).toBe("done");
    expect(state?.dataset["stateKind"]).toBe("done");
    expect(row.querySelector(":scope > .lines .line-state")).toBeNull();
    const order = [...row.children].map((child) => child.className.split(" ")[0]);
    expect(order).toEqual(["line-text", "line-state", "line-mark", "lines"]);
  });

  it("a_newer_view_without_the_state_takes_the_element_off", () => {
    const { panel } = opened({ parts: withSteps(doneLine("step-0", "Step: plan")) });
    const row = drawnLine(panel.element, "Step: plan");
    expect(row.querySelector(":scope > .line-state")).not.toBeNull();

    panel.update(
      projectViewOf(
        { parts: withSteps(line("step-0", "Step: plan", { lines: [line("place", "Its place")] })) },
        { revision: 2 },
      ),
    );

    expect(drawnLine(panel.element, "Step: plan")).toBe(row);
    expect(row.querySelector(":scope > .line-state")).toBeNull();
  });

  it("the_step_lines_stand_in_the_order_the_view_gives", () => {
    const { panel } = opened({
      parts: withSteps(line("step-1", "Step: build"), doneLine("step-0", "Step: plan")),
    });

    const change = drawnLine(panel.element, "Change in flight: first");
    const steps = [...change.querySelectorAll<HTMLElement>(":scope > .lines > .line")];
    expect(steps.map((step) => step.querySelector(":scope > .line-text")?.textContent)).toEqual([
      "Step: build",
      "Step: plan",
    ]);
    expect(steps.map((step) => step.querySelector(":scope > .line-state")?.textContent)).toEqual([
      undefined,
      "done",
    ]);
  });

  it("a_step_turning_done_while_focus_is_in_the_project_name_field_keeps_the_text_and_focus_and_announces_nothing", () => {
    const { root, renderer } = mountRenderer();
    const row = rowOf("alpha", { field: fieldOf() });
    const running = line("step-0", "Step: plan", { lines: [line("place", "Its place")] });
    renderer.draw(projectViewOf({ list: [row], parts: withSteps(running) }));
    press(root.querySelector(":scope > header .header-project button"));
    const input = root.querySelector<HTMLInputElement>(".list-layer input");
    if (input === null) throw new Error("no field");
    input.focus();
    input.value = "a half-typed name";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    const spoken = () =>
      [...root.querySelectorAll("[aria-live], [role=status], [role=alert]")]
        .map((region) => region.textContent)
        .join("|");
    const before = spoken();

    renderer.draw(
      projectViewOf(
        { list: [row], parts: withSteps(doneLine("step-0", "Step: plan")) },
        { revision: 2 },
      ),
    );

    expect(drawnLine(root, "Step: plan").querySelector(":scope > .line-state")?.textContent).toBe(
      "done",
    );
    expect(root.querySelector(".list-layer input")).toBe(input);
    expect(input.value).toBe("a half-typed name");
    expect(document.activeElement).toBe(input);
    expect(spoken()).toBe(before);
  });
});
