import { afterEach, describe, expect, it } from "vitest";
import type { Row, View } from "../../src/bridge";
import { createProjectList } from "../../src/view/project-list";
import { buttonLabelled, mount, settle } from "./support/dom";
import { fieldOf, rowOf } from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";

afterEach(() => document.body.replaceChildren());

function listWith(rows: Row[]) {
  const mounted = mount();
  const panel = createProjectList(mounted.surface, listView(rows));
  if (panel === null) throw new Error("no list");
  document.body.append(panel.element);
  const update = (next: Row[], extra: Partial<View> = {}) =>
    panel.update(listView(next, { revision: 2, ...extra }));
  return { ...mounted, panel, update };
}

function inputOf(root: ParentNode): HTMLInputElement {
  const input = root.querySelector("input");
  if (input === null) throw new Error("no field");
  return input;
}

function type(input: HTMLInputElement, text: string): void {
  input.focus();
  input.value = text;
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

function enter(input: HTMLInputElement): void {
  input.dispatchEvent(
    new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }),
  );
}

const open = (root: ParentNode) => buttonLabelled(root, "Open the project");

describe("the field", () => {
  it("the_field_has_the_visible_label_project_name_as_its_accessible_name", () => {
    const { panel } = listWith([rowOf("alpha", { field: fieldOf() })]);

    const input = inputOf(panel.element);
    expect(input.labels?.[0]?.textContent).toContain("Project name");
    expect(input.getAttribute("aria-label")).toBeNull();
  });

  it("a_screen_reader_name_is_given_while_several_instances_are_listed", () => {
    const { panel } = listWith([
      rowOf("alpha", {
        field: fieldOf({
          label_name: "Project name for alpha",
          open_name: "Open the project in alpha",
        }),
      }),
    ]);

    expect(inputOf(panel.element).getAttribute("aria-label")).toBe("Project name for alpha");
    expect(open(panel.element)?.getAttribute("aria-label")).toBe("Open the project in alpha");
  });

  it("a_row_with_no_field_draws_none", () => {
    const { panel } = listWith([rowOf("alpha")]);

    expect(panel.element.querySelector("input")).toBeNull();
  });
});

describe("the control", () => {
  it("the_control_is_offered_only_when_offered_is_true_and_the_text_holds_a_non_space_character", () => {
    const { panel, update } = listWith([rowOf("alpha", { field: fieldOf() })]);
    const input = inputOf(panel.element);
    expect(open(panel.element)?.hidden).toBe(true);

    type(input, "   ");
    expect(open(panel.element)?.hidden).toBe(true);

    type(input, " tracker18 ");
    expect(open(panel.element)?.hidden).toBe(false);

    update([rowOf("alpha", { field: fieldOf({ offered: false, withdrawn: "No server" }) })]);
    expect(open(panel.element)?.hidden).toBe(true);
    update([rowOf("alpha", { field: fieldOf() })]);
    expect(open(panel.element)?.hidden).toBe(false);
  });

  it("a_field_of_spaces_with_enter_calls_nothing", () => {
    const { panel, bridge } = listWith([rowOf("alpha", { field: fieldOf() })]);
    const input = inputOf(panel.element);

    type(input, "   ");
    enter(input);

    expect(bridge.openProject).not.toHaveBeenCalled();
  });

  it("enter_calls_open_project_with_the_text_exactly_as_typed", () => {
    const { panel, bridge } = listWith([rowOf("alpha", { field: fieldOf() })]);
    const input = inputOf(panel.element);

    type(input, " my project  x ");
    enter(input);

    expect(bridge.openProject).toHaveBeenCalledExactlyOnceWith("/work/alpha", " my project  x ");
  });

  it("pressing_the_control_does_what_enter_does", () => {
    const { panel, bridge } = listWith([rowOf("alpha", { field: fieldOf() })]);
    type(inputOf(panel.element), "tracker18");

    open(panel.element)?.click();

    expect(bridge.openProject).toHaveBeenCalledExactlyOnceWith("/work/alpha", "tracker18");
  });

  it("enter_while_the_field_is_withdrawn_calls_nothing", () => {
    const { panel, bridge } = listWith([
      rowOf("alpha", { field: fieldOf({ offered: false, withdrawn: "No server" }) }),
    ]);
    const input = inputOf(panel.element);

    type(input, "tracker18");
    enter(input);

    expect(bridge.openProject).not.toHaveBeenCalled();
  });
});

describe("the lines", () => {
  it("the_withdrawn_line_shows_and_keeps_the_typed_text", () => {
    const { panel, update } = listWith([rowOf("alpha", { field: fieldOf() })]);
    type(inputOf(panel.element), "tracker18");

    update([
      rowOf("alpha", {
        field: fieldOf({ offered: false, withdrawn: "The server is not reachable" }),
      }),
    ]);

    expect(panel.element.querySelector(".field-withdrawn")?.textContent).toBe(
      "The server is not reachable",
    );
    expect(inputOf(panel.element).value).toBe("tracker18");
  });

  it("the_being_read_line_shows_inside_the_live_region", () => {
    const { panel } = listWith([
      rowOf("alpha", { field: fieldOf({ reading: "Reading tracker18" }) }),
    ]);

    expect(panel.element.querySelector("[role=status] .field-reading")?.textContent).toBe(
      "Reading tracker18",
    );
  });

  it("a_refusal_shows_as_text_inside_a_live_region_the_field_keeps_its_text_and_takes_focus", () => {
    const { panel, update } = listWith([
      rowOf("alpha", { field: fieldOf() }),
      rowOf("beta", { field: fieldOf() }),
    ]);
    const [input] = panel.element.querySelectorAll("input");
    type(input as HTMLInputElement, "nope");
    (panel.element.querySelectorAll("input")[1] as HTMLInputElement).focus();

    update([
      rowOf("alpha", { field: fieldOf({ refusal: "No such project" }) }),
      rowOf("beta", { field: fieldOf() }),
    ]);

    const region = panel.element.querySelector("[role=status]");
    expect(region?.querySelector(".field-refusal")?.textContent).toBe("No such project");
    expect(input?.value).toBe("nope");
    expect(document.activeElement).toBe(input);
  });

  it("an_unusable_line_takes_focus_to_the_field_the_same_way", () => {
    const { panel, update } = listWith([rowOf("alpha", { field: fieldOf() })]);
    const input = inputOf(panel.element);
    document.body.appendChild(document.createElement("button")).focus();

    update([rowOf("alpha", { field: fieldOf({ unusable: "The answer could not be used" }) })]);

    expect(panel.element.querySelector(".field-unusable")?.textContent).toBe(
      "The answer could not be used",
    );
    expect(document.activeElement).toBe(input);
  });

  it("the_same_refusal_in_a_newer_view_does_not_take_focus_again", () => {
    const { update } = listWith([
      rowOf("alpha", { field: fieldOf({ refusal: "No such project" }) }),
    ]);
    const elsewhere = document.body.appendChild(document.createElement("button"));
    elsewhere.focus();

    update([rowOf("alpha", { field: fieldOf({ refusal: "No such project" }) })]);

    expect(document.activeElement).toBe(elsewhere);
  });

  it("the_open_now_line_shows_above_the_field", () => {
    const { panel } = listWith([
      rowOf("alpha", {
        field: fieldOf(),
        open_now: { project: "tracker18", text: "Open now: tracker18" },
      }),
    ]);

    const line = panel.element.querySelector(".open-now");
    expect(line?.textContent).toBe("Open now: tracker18");
    expect(line?.compareDocumentPosition(inputOf(panel.element))).toBe(
      Node.DOCUMENT_POSITION_FOLLOWING,
    );
  });
});

describe("a newer view", () => {
  it("a_newer_view_never_clears_the_text_or_moves_focus", () => {
    const { panel, update } = listWith([rowOf("alpha", { field: fieldOf() })]);
    const input = inputOf(panel.element);
    type(input, "tracker18");

    update([rowOf("alpha", { field: fieldOf(), projects_line: "Two projects" })]);

    expect(inputOf(panel.element)).toBe(input);
    expect(input.value).toBe("tracker18");
    expect(document.activeElement).toBe(input);
  });

  it("when_the_control_with_focus_is_withdrawn_focus_goes_to_the_field_and_never_to_the_page", () => {
    // CP-79: "When a reading removes the control that has focus, focus goes to what takes its
    // place, and nowhere else"; FDR R-124: focus never falls to the page itself.
    const { panel, update } = listWith([rowOf("alpha", { field: fieldOf() })]);
    const input = inputOf(panel.element);
    type(input, "tracker18");
    open(panel.element)?.focus();
    expect(document.activeElement).toBe(open(panel.element));

    update([
      rowOf("alpha", {
        field: fieldOf({ offered: false, withdrawn: "The server is not reachable" }),
      }),
    ]);

    expect(document.activeElement).toBe(input);
    expect(input.value).toBe("tracker18");
  });

  it("the_text_typed_in_a_row_stays_with_that_row", () => {
    const { panel, update } = listWith([
      rowOf("alpha", { field: fieldOf() }),
      rowOf("beta", { field: fieldOf() }),
    ]);
    type(panel.element.querySelectorAll("input")[1] as HTMLInputElement, "for-beta");

    update([rowOf("beta", { field: fieldOf() }), rowOf("alpha", { field: fieldOf() })]);

    const inputs = [...panel.element.querySelectorAll("input")];
    expect(inputs.map((input) => input.value)).toEqual(["for-beta", ""]);
  });

  it("focus_goes_to_the_first_field_when_the_list_becomes_the_body", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(
      listView([rowOf("alpha", { field: fieldOf() }), rowOf("beta", { field: fieldOf() })]),
    );

    expect(document.activeElement).toBe(root.querySelector("input"));
  });
});

it("a_named_refusal_mutates_its_status_once_and_keeps_the_field", async () => {
  const { panel, update } = listWith([rowOf("alpha", { field: fieldOf() })]);
  const input = inputOf(panel.element);
  type(input, "missing-project");
  const region = panel.element.querySelector("[role=status]");
  if (region === null) throw new Error("no field status");
  const messages: string[] = [];
  const observer = new MutationObserver(() => messages.push(region.textContent ?? ""));
  observer.observe(region, { subtree: true, childList: true, characterData: true });
  const refusal = 'Could not open "missing-project": No journey folder.';
  update([rowOf("alpha", { field: fieldOf({ refusal }) })]);
  await settle();
  expect(messages).toEqual([refusal]);
  expect(input.value).toBe("missing-project");
  expect(document.activeElement).toBe(input);
  update([rowOf("alpha", { field: fieldOf({ refusal }) })], { revision: 3 });
  await settle();
  expect(messages).toEqual([refusal]);
  expect(document.activeElement).toBe(input);
  observer.disconnect();
});
