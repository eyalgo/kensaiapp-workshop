import { afterEach, describe, expect, it } from "vitest";
import type { Row, View } from "../../src/bridge";
import { createProjectList } from "../../src/view/project-list";
import { buttonLabelled, mount, press } from "./support/dom";
import { userEvent } from "vitest/browser";
import { CORE_CHOOSING, REMOVAL, fieldOf, rowOf, viewOf } from "./support/fixtures";

afterEach(() => document.body.replaceChildren());

function viewOfRows(rows: Row[], extra: Partial<View> = {}): View {
  return viewOf({ screen: "project_list", instances: rows }, extra);
}

function listOf(rows: Row[]) {
  const mounted = mount();
  const panel = createProjectList(mounted.surface, viewOfRows(rows));
  if (panel === null) throw new Error("no project list for this body");
  document.body.append(panel.element);
  return { ...mounted, panel };
}

function rowsOf(panel: { element: HTMLElement }): HTMLElement[] {
  return [...panel.element.querySelectorAll<HTMLElement>(".instance-row")];
}

function rowAt(panel: { element: HTMLElement }, index: number): HTMLElement {
  const row = rowsOf(panel)[index];
  if (row === undefined) throw new Error(`no row at ${index}`);
  return row;
}

function textOf(row: HTMLElement, selector: string): string | null {
  return row.querySelector(selector)?.textContent ?? null;
}

describe("the rows", () => {
  it("each_row_shows_name_path_copy_path_and_the_projects_line", () => {
    const { bridge, panel } = listOf([rowOf("alpha", { projects_line: "No projects yet" })]);
    const row = rowAt(panel, 0);

    expect(textOf(row, ".instance-name")).toBe("alpha");
    expect(textOf(row, "code")).toBe("/work/alpha");
    expect(textOf(row, ".projects-line")).toBe("No projects yet");
    press(buttonLabelled(row, "Copy path"));
    expect(bridge.copyPath).toHaveBeenCalledExactlyOnceWith({ instance_path: "/work/alpha" });
  });

  it("missing_is_drawn_in_words_when_the_view_says_so_and_not_otherwise", () => {
    const { panel } = listOf([rowOf("alpha", { missing: "Missing" }), rowOf("beta")]);

    expect(textOf(rowAt(panel, 0), ".missing")).toBe("Missing");
    expect(textOf(rowAt(panel, 1), ".missing")).toBeNull();
  });

  it("the_no_core_line_shows_only_on_the_row_that_carries_it", () => {
    const { panel } = listOf([
      rowOf("alpha", { no_core: "ka-desk cannot find KensaiApp for this one" }),
      rowOf("beta"),
    ]);

    expect(textOf(rowAt(panel, 0), ".no-core")).toBe("ka-desk cannot find KensaiApp for this one");
    expect(textOf(rowAt(panel, 1), ".no-core")).toBeNull();
  });

  it("every_row_offers_remove_from_the_list", () => {
    const { panel } = listOf([rowOf("alpha", { missing: "Missing" }), rowOf("beta")]);

    const rows = rowsOf(panel);
    expect(rows).toHaveLength(2);
    for (const row of rows) expect(buttonLabelled(row, REMOVAL.label)).not.toBeNull();
  });

  it("rows_follow_the_view_order", () => {
    const { panel } = listOf([rowOf("gamma"), rowOf("alpha"), rowOf("beta")]);

    expect(rowsOf(panel).map((row) => textOf(row, ".instance-name"))).toEqual([
      "gamma",
      "alpha",
      "beta",
    ]);
  });

  it("the_row_decides_nothing_a_row_without_missing_is_not_marked", () => {
    const { panel } = listOf([rowOf("missing", { path: "/gone/missing", id: "/gone/missing" })]);
    const row = rowAt(panel, 0);

    expect(textOf(row, ".missing")).toBeNull();
    expect(row.classList.contains("missing")).toBe(false);
  });

  it("the_first_control_is_the_first_rows_copy_path", () => {
    const { panel } = listOf([rowOf("alpha"), rowOf("beta")]);

    expect(panel.firstControl()).toBe(buttonLabelled(rowAt(panel, 0), "Copy path"));
  });

  it("tab_reaches_name_path_field_control_and_removal_in_that_order", async () => {
    const { panel } = listOf([rowOf("alpha", { field: fieldOf() })]);
    const input = panel.element.querySelector("input");
    if (input === null) throw new Error("no field");
    input.value = "tracker18";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    const row = rowAt(panel, 0);
    const reached: (string | null)[] = [];

    row.querySelector<HTMLElement>(".instance-name")?.focus();
    buttonLabelled(row, "Copy path")?.focus();
    for (let step = 0; step < 4; step += 1) {
      reached.push(
        document.activeElement instanceof HTMLElement
          ? (document.activeElement.getAttribute("aria-label") ??
              document.activeElement.textContent)
          : null,
      );
      if (step < 3) await userEvent.tab();
    }

    expect(reached).toEqual(["Copy path", "", "Open the project", REMOVAL.label]);
  });

  it("another_body_gets_no_project_list", () => {
    const { surface } = mount();
    expect(createProjectList(surface, viewOf(CORE_CHOOSING))).toBeNull();
  });
});

describe("a new view of the list", () => {
  it("a_row_kept_between_views_keeps_its_node_its_focus_and_its_open_confirmation", () => {
    const { panel } = listOf([rowOf("alpha"), rowOf("beta")]);
    const alpha = rowAt(panel, 0);
    const opener = press(buttonLabelled(alpha, REMOVAL.label));

    panel.update(
      viewOfRows([rowOf("alpha", { projects_line: "Two projects" }), rowOf("beta")], {
        revision: 2,
      }),
    );

    expect(rowAt(panel, 0)).toBe(alpha);
    expect(textOf(alpha, ".projects-line")).toBe("Two projects");
    expect(alpha.querySelector<HTMLElement>(".removal-confirmation")?.hidden).toBe(false);
    expect(opener.isConnected).toBe(true);
  });

  it("a_row_that_leaves_the_view_goes_and_the_others_keep_their_nodes", () => {
    const { panel } = listOf([rowOf("alpha"), rowOf("beta"), rowOf("gamma")]);
    const [alpha, gamma] = [rowAt(panel, 0), rowAt(panel, 2)];

    panel.update(viewOfRows([rowOf("alpha"), rowOf("gamma")], { revision: 2 }));

    expect(rowsOf(panel)).toEqual([alpha, gamma]);
  });

  it("a_row_that_joins_takes_its_place_in_the_view_order", () => {
    const { panel } = listOf([rowOf("alpha"), rowOf("gamma")]);
    const [alpha, gamma] = [rowAt(panel, 0), rowAt(panel, 1)];

    panel.update(viewOfRows([rowOf("alpha"), rowOf("beta"), rowOf("gamma")], { revision: 2 }));

    const rows = rowsOf(panel);
    expect(rows.map((row) => textOf(row, ".instance-name"))).toEqual(["alpha", "beta", "gamma"]);
    expect(rowAt(panel, 0)).toBe(alpha);
    expect(rowAt(panel, 2)).toBe(gamma);
  });

  it("a_row_gains_and_loses_its_missing_word_as_the_view_says", () => {
    const { panel } = listOf([rowOf("alpha")]);
    const alpha = rowAt(panel, 0);

    panel.update(viewOfRows([rowOf("alpha", { missing: "Missing" })], { revision: 2 }));
    expect(textOf(alpha, ".missing")).toBe("Missing");

    panel.update(viewOfRows([rowOf("alpha")], { revision: 3 }));
    expect(textOf(alpha, ".missing")).toBeNull();
  });
});
