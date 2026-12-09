import { afterEach, describe, expect, it } from "vitest";
import type { View } from "../../src/bridge";
import { createSetupPanel, type SetupPanel } from "../../src/view/setup-screens";
import { buttonLabelled, mount, press, settle } from "./support/dom";
import {
  ADDRESS,
  CHECKING,
  CORE_CHOOSING,
  FIRST_USE,
  LOOKING,
  MISSING_TOOLS,
  viewOf,
} from "./support/fixtures";

afterEach(() => document.body.replaceChildren());

function panelOf(view: View) {
  const mounted = mount();
  const panel: SetupPanel | null = createSetupPanel(mounted.surface, view);
  if (panel === null) throw new Error("no setup panel for this body");
  document.body.append(panel.element);
  return { ...mounted, panel };
}

describe("the checking and missing-tools bodies", () => {
  it("the_checking_body_offers_no_first_use_or_core_control", () => {
    const { panel } = panelOf(viewOf(CHECKING));
    expect(panel.element.textContent).toContain("Checking for tools");
    expect(panel.element.querySelector("button, a, input")).toBeNull();
    expect(panel.firstControl()).toBeNull();
  });

  it("missing_tools_names_each_tool_and_points_each_to_the_address", () => {
    const { panel } = panelOf(viewOf(MISSING_TOOLS));
    const names = [...panel.element.querySelectorAll(".tool-name")].map((n) => n.textContent);
    expect(names).toEqual(["Claude Code", "uv"]);
    const rows = [...panel.element.querySelectorAll("li")];
    expect(rows).toHaveLength(2);
    for (const row of rows) expect(row.querySelector("a")?.textContent).toBe(ADDRESS);
    expect(panel.element.textContent).toContain(MISSING_TOOLS.tools[0].how_to_get);
  });

  it("check_again_sends_read_view_with_check_tools_again", () => {
    const { bridge, panel } = panelOf(viewOf(MISSING_TOOLS, { revision: 7 }));
    press(buttonLabelled(panel.element, "Check again"));
    expect(bridge.readView).toHaveBeenCalledExactlyOnceWith(7, "check_tools_again");
  });

  it("the_missing_tools_screen_offers_no_move_and_no_answer", () => {
    const { panel } = panelOf(viewOf(MISSING_TOOLS));
    expect(panel.element.querySelector("input, textarea, select")).toBeNull();
    const labels = [...panel.element.querySelectorAll("button")].map((b) => b.textContent);
    for (const label of labels) expect(["Check again", "Copy address"]).toContain(label);
  });

  it("a_new_view_shows_the_checking_line_and_keeps_the_check_again_control_and_its_focus", () => {
    const { panel } = panelOf(viewOf(MISSING_TOOLS));
    const again = press(buttonLabelled(panel.element, "Check again"));
    expect(panel.element.querySelector(".looking")).toBeNull();

    panel.update(
      viewOf({ ...MISSING_TOOLS, looking: "Checking for the tools again" }, { revision: 2 }),
    );

    expect(panel.element.querySelector(".looking")?.textContent).toBe(
      "Checking for the tools again",
    );
    expect(buttonLabelled(panel.element, "Check again")).toBe(again);
    expect(document.activeElement).toBe(again);
  });
});

describe("a new view of the same screen", () => {
  it("a_new_view_with_the_same_missing_tools_keeps_focus_on_a_tools_address_control", () => {
    const { panel } = panelOf(viewOf(MISSING_TOOLS));
    const copy = press(panel.element.querySelector("li button"));

    panel.update(viewOf(MISSING_TOOLS, { revision: 2 }));

    expect(document.activeElement).toBe(copy);
    expect(panel.element.contains(copy)).toBe(true);
  });

  it("a_new_view_with_other_missing_tools_lists_exactly_those", () => {
    const { panel } = panelOf(viewOf(MISSING_TOOLS));
    const [first] = MISSING_TOOLS.tools;

    panel.update(viewOf({ ...MISSING_TOOLS, tools: [first] }, { revision: 2 }));

    const names = [...panel.element.querySelectorAll(".tool-name")].map((n) => n.textContent);
    expect(names).toEqual(["Claude Code"]);
  });

  it("a_core_choosing_view_of_another_instance_acts_on_that_instance", () => {
    const { bridge, panel } = panelOf(viewOf(CORE_CHOOSING));
    const beta = { id: "/work/beta", name: "beta" };

    panel.update(viewOf({ ...CORE_CHOOSING, instance: beta }, { revision: 2 }));
    press(buttonLabelled(panel.element, CORE_CHOOSING.choose));
    press(buttonLabelled(panel.element, CORE_CHOOSING.removal.label));
    press(buttonLabelled(panel.element, CORE_CHOOSING.removal.remove));

    expect(bridge.chooseInstanceCore).toHaveBeenCalledExactlyOnceWith("/work/beta");
    expect(bridge.removeInstance).toHaveBeenCalledExactlyOnceWith("/work/beta");
  });
});

describe("the first-use body", () => {
  it("first_use_has_its_heading_choose_control_and_address_in_full", () => {
    const { panel } = panelOf(viewOf(FIRST_USE));
    expect(panel.element.querySelector("h2")?.textContent).toBe(FIRST_USE.heading);
    expect(panel.element.textContent).toContain(FIRST_USE.explanation);
    expect(panel.element.textContent).toContain(FIRST_USE.no_kensaiapp);
    expect(buttonLabelled(panel.element, FIRST_USE.choose)).toBe(panel.firstControl());
    expect(panel.element.querySelector("a")?.textContent).toBe(ADDRESS);
  });

  it("choose_instance_folder_sends_add_instance_and_a_cancel_returns_focus_to_it", async () => {
    const { bridge, panel } = panelOf(viewOf(FIRST_USE));
    bridge.addInstance.mockResolvedValue({ outcome: "cancelled" });
    const choose = buttonLabelled(panel.element, FIRST_USE.choose);
    const elsewhere = document.body.appendChild(document.createElement("button"));
    elsewhere.focus();

    choose?.click();
    await settle();

    expect(bridge.addInstance).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(choose);
  });
});

describe("the looking body", () => {
  it("the_looking_body_names_that_ka_desk_is_looking_for_the_instances_kensaiapp", () => {
    const { panel } = panelOf(viewOf(LOOKING));
    expect(panel.element.textContent).toContain(LOOKING.message);
    expect(panel.element.textContent).toContain("alpha");
    expect(panel.element.querySelector("button, a, input")).toBeNull();
  });
});

describe("the core-choosing body", () => {
  it("core_choosing_names_the_instance_by_folder_offers_choose_and_removal_and_the_address", () => {
    const { panel } = panelOf(viewOf(CORE_CHOOSING));
    expect(panel.element.textContent).toContain(CORE_CHOOSING.message);
    expect(buttonLabelled(panel.element, CORE_CHOOSING.choose)).toBe(panel.firstControl());
    expect(buttonLabelled(panel.element, CORE_CHOOSING.removal.label)).not.toBeNull();
    expect(panel.element.querySelector("a")?.textContent).toBe(ADDRESS);
  });

  it("core_choosing_shows_the_refusal_kept_unusable_and_checking_lines_when_the_view_has_them", () => {
    const bare = panelOf(viewOf(CORE_CHOOSING));
    for (const line of [".kept-unusable", ".refusal", ".checking"]) {
      expect(bare.panel.element.querySelector(line)?.textContent ?? "").toBe("");
    }
    document.body.replaceChildren();

    const full = panelOf(
      viewOf({
        ...CORE_CHOOSING,
        kept_unusable: "The folder chosen before can no longer be used.",
        refusal: "That folder cannot serve as KensaiApp's folder.",
        checking: "Checking KensaiApp's folder",
      }),
    );
    expect(full.panel.element.querySelector(".kept-unusable")?.textContent).toBe(
      "The folder chosen before can no longer be used.",
    );
    expect(full.panel.element.querySelector(".refusal")?.textContent).toBe(
      "That folder cannot serve as KensaiApp's folder.",
    );
    expect(full.panel.element.querySelector(".checking")?.textContent).toBe(
      "Checking KensaiApp's folder",
    );
  });

  it("choose_kensaiapps_folder_sends_choose_instance_core_with_the_instance_id", () => {
    const { bridge, panel } = panelOf(viewOf(CORE_CHOOSING));
    press(buttonLabelled(panel.element, CORE_CHOOSING.choose));
    expect(bridge.chooseInstanceCore).toHaveBeenCalledExactlyOnceWith("/work/alpha");
  });

  it("a_cancelled_core_chooser_leaves_the_screen_and_focus_as_they_were", async () => {
    const { bridge, panel } = panelOf(viewOf(CORE_CHOOSING));
    bridge.chooseInstanceCore.mockResolvedValue({ outcome: "cancelled" });
    const choose = press(buttonLabelled(panel.element, CORE_CHOOSING.choose));
    const before = panel.element.innerHTML;
    await settle();

    expect(document.activeElement).toBe(choose);
    expect(panel.element.innerHTML).toBe(before);
  });

  it("a_new_view_of_the_same_screen_updates_its_lines_and_keeps_the_controls", () => {
    const { panel } = panelOf(viewOf(CORE_CHOOSING));
    const choose = press(buttonLabelled(panel.element, CORE_CHOOSING.choose));

    panel.update(viewOf({ ...CORE_CHOOSING, refusal: "Refused." }, { revision: 2 }));

    expect(panel.element.querySelector(".refusal")?.textContent).toBe("Refused.");
    expect(buttonLabelled(panel.element, CORE_CHOOSING.choose)).toBe(choose);
    expect(document.activeElement).toBe(choose);
  });
});
