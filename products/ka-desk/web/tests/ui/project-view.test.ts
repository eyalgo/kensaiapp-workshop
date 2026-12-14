import { afterEach, describe, expect, it } from "vitest";
import type { Line } from "../../src/bridge";
import { createProjectView } from "../../src/view/project-view";
import { buttonLabelled, mount, press, settle } from "./support/dom";
import { CORE_CHOOSING, PARTS, projectBody, projectViewOf, viewOf } from "./support/fixtures";

afterEach(() => document.body.replaceChildren());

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
  it("five_parts_are_drawn_in_the_given_order_with_nested_lines", () => {
    const { panel } = opened();

    const parts = partsOf(panel.element);
    expect(parts.map((part) => part.querySelector(".part-heading")?.textContent)).toEqual(
      PARTS.map((part) => part.heading),
    );
    expect(parts.map((part) => part.dataset["part"])).toEqual(PARTS.map((part) => part.key));
    const running = parts[1] as HTMLElement;
    const outer = running.querySelector<HTMLElement>(":scope > .lines > .line");
    expect(outer?.querySelector(":scope > .line-text")?.textContent).toBe("A change walk");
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
