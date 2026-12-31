import { afterEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import type { Line, Part } from "../../src/bridge";
import { projectViewOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";

afterEach(async () => {
  document.documentElement.style.removeProperty("font-size");
  document.body.replaceChildren();
  await page.viewport(414, 896);
});

const MARKUP = "<img src=x onerror=alert(1)>";

function stepLine(key: string, text: string, extra: Partial<Line> = {}): Line {
  return { key, text, ...extra };
}

/** The four parts, with the change in flight in the second, as the core gives them. */
function fourParts(change: Line, extra: readonly Line[] = []): Part[] {
  return [
    { key: "waits", heading: "What waits on you", lines: [{ key: "w", text: "Nothing waits" }] },
    {
      key: "stands",
      heading: "Where the project stands",
      lines: [{ key: "open-0", text: "Open station: One" }, change, ...extra],
    },
    { key: "next", heading: "Seeds not yet picked", lines: [{ key: "n", text: "A seed" }] },
    { key: "walked", heading: "Walked so far", lines: [{ key: "d", text: "3 stations" }] },
  ];
}

const UNDER_THE_CHANGE: Line[] = [
  stepLine("request", "Its change request's path can't be shown yet.", { unseen: false }),
  stepLine("step-plan", "Step: plan", {
    unseen: true,
    state: { kind: "done", text: "done" },
    lines: [stepLine("step-plan-run", "Identified as run-1", { unseen: true })],
  }),
  stepLine("step-build", "Step: build", {
    unseen: true,
    state: { kind: "running", text: "running" },
  }),
];

function drawn(parts: Part[], extra: Parameters<typeof projectViewOf>[1] = {}) {
  const mounted = mountRenderer();
  mounted.renderer.draw(projectViewOf({ parts }, extra));
  return mounted;
}

function lineNamed(root: HTMLElement, text: string): HTMLElement {
  const found = [...root.querySelectorAll<HTMLElement>(".line")].find(
    (each) => each.querySelector(":scope > .line-text")?.textContent === text,
  );
  if (found === undefined) throw new Error(`no line ${text}`);
  return found;
}

describe("the change in flight, in the part that tells where the project stands", () => {
  it("stands_under_an_ink_rule_after_the_stations_lines_and_is_the_only_one_with_it", () => {
    const { root } = drawn(
      fourParts({ key: "change", text: "Change in flight: first", lines: UNDER_THE_CHANGE }),
    );

    const change = lineNamed(root, "Change in flight: first");
    const station = lineNamed(root, "Open station: One");
    expect(change.dataset["lineKey"]).toBe("change");
    expect(getComputedStyle(change).borderTopWidth).not.toBe("0px");
    expect(getComputedStyle(station).borderTopWidth).toBe("0px");
    expect(change.getBoundingClientRect().top).toBeGreaterThan(
      station.getBoundingClientRect().bottom,
    );
    expect(root.querySelectorAll(".part")).toHaveLength(4);
  });

  it("a_line_not_drawn_takes_no_room_no_focus_and_no_tab_stop_and_is_not_a_live_region", () => {
    const { root } = drawn(
      fourParts({ key: "change", text: "Change in flight: first", lines: UNDER_THE_CHANGE }),
    );

    const plan = lineNamed(root, "Step: plan");
    const build = lineNamed(root, "Step: build");
    for (const hidden of [plan, build, lineNamed(root, "Identified as run-1")]) {
      const box = hidden.getBoundingClientRect();
      expect(box.width, hidden.textContent ?? "").toBeLessThanOrEqual(1);
      expect(box.height, hidden.textContent ?? "").toBeLessThanOrEqual(1);
      expect(hidden.hasAttribute("tabindex")).toBe(false);
      expect(hidden.closest("[aria-live], [role=status], [role=alert]")).toBeNull();
      expect(hidden.getAttribute("aria-hidden")).toBeNull();
      expect(getComputedStyle(hidden).display).not.toBe("none");
      expect(getComputedStyle(hidden).visibility).toBe("visible");
    }
    expect(plan.querySelector(":scope > .line-state")?.textContent).toBe("done");
    expect(build.querySelector(":scope > .line-state")?.getAttribute("data-state-kind")).toBe(
      "running",
    );
    expect(plan.textContent).toContain("Identified as run-1");
    // The one line that is drawn keeps its focus target.
    const request = lineNamed(root, "Its change request's path can't be shown yet.");
    expect(request.tabIndex).toBe(-1);
  });

  it("a_line_not_drawn_reads_no_mark_since_the_word_beside_the_changes_name_tells_it", () => {
    const { root } = drawn(
      fourParts({
        key: "change",
        text: "Change in flight: first",
        mark: { key: "mark-2", text: "build running · just now" },
        lines: [
          stepLine("step-build", "Step: build", {
            unseen: true,
            state: { kind: "running", text: "running" },
            mark: { key: "mark-1", text: "New · just now" },
          }),
        ],
      }),
    );

    expect(lineNamed(root, "Step: build").textContent).toBe("Step: buildrunning");
    const marks = [...root.querySelectorAll(".line-mark")].map((mark) => mark.textContent);
    expect(marks).toEqual(["build running · just now"]);
  });

  it("a_nested_list_of_only_lines_not_drawn_leaves_no_bar_or_padding_on_screen", () => {
    const { root } = drawn(
      fourParts({
        key: "change",
        text: "Change in flight: first",
        lines: [UNDER_THE_CHANGE[1] as Line, UNDER_THE_CHANGE[2] as Line],
      }),
    );

    const nested = lineNamed(root, "Change in flight: first").querySelector<HTMLElement>(
      ":scope > .lines",
    );
    expect(nested?.classList.contains("lines-unseen")).toBe(true);
    expect(nested?.getBoundingClientRect().height).toBeLessThanOrEqual(1);
  });

  it("a_step_word_shows_beside_the_changes_name_as_the_changes_own_mark", () => {
    const { root } = drawn(
      fourParts({
        key: "change",
        text: "Change in flight: first",
        mark: { key: "mark-3", text: "plan done, build running · just now" },
        lines: UNDER_THE_CHANGE,
      }),
    );

    const change = lineNamed(root, "Change in flight: first");
    expect(change.querySelector(":scope > .line-mark")?.textContent).toBe(
      "plan done, build running · just now",
    );
  });

  it("a_change_key_step_name_or_run_holding_markup_shows_as_text_and_adds_no_element", () => {
    const { root } = drawn(
      fourParts({
        key: "change",
        text: `Change in flight: ${MARKUP}`,
        mark: { key: "mark-3", text: `${MARKUP} done · just now` },
        lines: [
          stepLine("step-x", `Step: ${MARKUP}`, {
            unseen: true,
            state: { kind: "running", text: "running" },
            lines: [stepLine("run-x", `Identified as ${MARKUP}`, { unseen: true })],
          }),
        ],
      }),
    );

    expect(root.querySelector("img")).toBeNull();
    const texts = [...root.querySelectorAll(".line-text")].map((each) => each.textContent);
    expect(texts).toContain(`Change in flight: ${MARKUP}`);
    expect(texts).toContain(`Step: ${MARKUP}`);
    expect(texts).toContain(`Identified as ${MARKUP}`);
    expect(root.querySelector(".line-mark")?.textContent).toBe(`${MARKUP} done · just now`);
  });

  it("a_newer_reading_moves_no_focus_and_a_step_word_replaced_rises_once", () => {
    const { root, renderer } = drawn(
      fourParts({ key: "change", text: "Change in flight: first", lines: UNDER_THE_CHANGE }),
      { reduced_motion: false },
    );
    const request = lineNamed(root, "Its change request's path can't be shown yet.");
    request.focus();
    expect(document.activeElement).toBe(request);

    renderer.draw(
      projectViewOf(
        {
          parts: fourParts({
            key: "change",
            text: "Change in flight: first",
            mark: { key: "mark-4", text: "plan done · just now" },
            lines: UNDER_THE_CHANGE,
          }),
        },
        { revision: 2, reduced_motion: false },
      ),
    );

    expect(document.activeElement).toBe(request);
    const mark = lineNamed(root, "Change in flight: first").querySelector(":scope > .line-mark");
    expect(mark?.getAnimations()).toHaveLength(1);

    renderer.draw(
      projectViewOf(
        {
          parts: fourParts({
            key: "change",
            text: "Change in flight: first",
            mark: { key: "mark-4", text: "plan done · 1 min ago" },
            lines: UNDER_THE_CHANGE,
          }),
        },
        { revision: 3, reduced_motion: false },
      ),
    );
    expect(mark?.textContent).toBe("plan done · 1 min ago");
    expect(mark?.getAnimations()).toHaveLength(1);
  });

  it("a_step_word_stands_still_when_motion_is_stopped", () => {
    const { root, renderer } = drawn(
      fourParts({ key: "change", text: "Change in flight: first", lines: UNDER_THE_CHANGE }),
      { reduced_motion: true },
    );
    renderer.draw(
      projectViewOf(
        {
          parts: fourParts({
            key: "change",
            text: "Change in flight: first",
            mark: { key: "mark-4", text: "plan done · just now" },
            lines: UNDER_THE_CHANGE,
          }),
        },
        { revision: 2, reduced_motion: true },
      ),
    );

    const mark = lineNamed(root, "Change in flight: first").querySelector(":scope > .line-mark");
    expect(mark?.textContent).toBe("plan done · just now");
    expect(mark?.getAnimations()).toEqual([]);
  });

  it("the_station_and_the_change_stay_on_screen_with_four_parts_at_each_size", async () => {
    for (const size of [
      { width: 1440, height: 900, text: "100%" },
      { width: 960, height: 900, text: "100%" },
      { width: 320, height: 700, text: "100%" },
      { width: 1440, height: 900, text: "200%" },
    ]) {
      await page.viewport(size.width, size.height);
      document.documentElement.style.fontSize = size.text;
      const { root } = drawn(
        fourParts({ key: "change", text: "Change in flight: first", lines: UNDER_THE_CHANGE }),
      );
      expect(root.querySelectorAll(".part")).toHaveLength(4);
      expect(document.scrollingElement?.scrollWidth ?? 0).toBeLessThanOrEqual(window.innerWidth);
      const station = lineNamed(root, "Open station: One").getBoundingClientRect();
      const change = lineNamed(root, "Change in flight: first").getBoundingClientRect();
      expect(change.height).toBeGreaterThan(0);
      expect(change.left).toBeGreaterThanOrEqual(0);
      expect(change.right).toBeLessThanOrEqual(window.innerWidth);
      expect(station.right).toBeLessThanOrEqual(window.innerWidth);
      if (size.width >= 960 && size.text === "100%") {
        expect(change.bottom).toBeLessThanOrEqual(window.innerHeight);
      }
    }
  });
});
