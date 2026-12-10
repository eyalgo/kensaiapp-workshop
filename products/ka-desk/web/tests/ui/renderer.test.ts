import { afterEach, describe, expect, it } from "vitest";
import { buttonLabelled, press, settle } from "./support/dom";
import {
  CHECKING,
  CONTROLS,
  CORE_CHOOSING,
  FIRST_USE,
  MISSING_TOOLS,
  REMOVAL,
  fakeBridge,
  projectViewOf,
  rowOf,
  viewOf,
} from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";
import { createMotion } from "../../src/motion";
import { createRenderer } from "../../src/view/renderer";

afterEach(() => document.body.replaceChildren());

const NOTICE = {
  message: "Could not read the saved list.",
  path: "/home/old/settings.unreadable-1.json",
};

describe("the title and the header", () => {
  it("the_document_title_is_the_views_title_and_changes_with_the_body", () => {
    const { renderer } = mountRenderer();

    renderer.draw(viewOf(FIRST_USE, { title: "Add an instance" }));
    expect(document.title).toBe("Add an instance");

    renderer.draw(viewOf(MISSING_TOOLS, { title: "Tools are missing", revision: 2 }));
    expect(document.title).toBe("Tools are missing");
  });

  it("the_header_shows_the_views_header", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(CHECKING, { header: "KensaiApp" }));
    expect(root.querySelector("h1")?.textContent).toBe("KensaiApp");
  });

  it("the_header_is_the_pages_banner_landmark_and_holds_the_heading", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(CHECKING, { header: "KensaiApp" }));
    // A `header` that is no descendant of `main` or a sectioning element is the page's banner.
    expect(root.querySelector(":scope > header")?.querySelector("h1")?.textContent).toBe(
      "KensaiApp",
    );
  });
});

describe("the project view", () => {
  it("the_project_view_screen_is_routed_and_the_title_follows_the_view", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(projectViewOf({}, { title: "tracker18 — Walk running" }));

    expect(root.querySelector("main .project-view")).not.toBeNull();
    expect(document.title).toBe("tracker18 — Walk running");
    expect(root.contains(document.activeElement)).toBe(true);
    expect(document.activeElement).not.toBe(document.body);

    renderer.draw(projectViewOf({}, { title: "tracker18 — Walk running, old", revision: 2 }));
    expect(document.title).toBe("tracker18 — Walk running, old");
  });

  it("a_newer_project_view_rebuilds_nothing_and_moves_no_focus", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf());
    const panel = root.querySelector(".project-view");
    const copy = root.querySelector<HTMLElement>(".project-view button");
    copy?.focus();

    renderer.draw(projectViewOf({ state: "State cannot be shown yet" }, { revision: 2 }));

    expect(root.querySelector(".project-view")).toBe(panel);
    expect(document.activeElement).toBe(copy);
  });
});

describe("focus", () => {
  it("a_body_change_focuses_the_first_control_of_the_new_body", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(viewOf(FIRST_USE));
    expect(document.activeElement).toBe(buttonLabelled(root, FIRST_USE.choose));

    renderer.draw(viewOf(MISSING_TOOLS, { revision: 2 }));
    expect(document.activeElement).toBe(buttonLabelled(root, "Check again"));

    renderer.draw(viewOf(CORE_CHOOSING, { revision: 3 }));
    expect(document.activeElement).toBe(buttonLabelled(root, CORE_CHOOSING.choose));
  });

  it("a_new_view_of_the_same_screen_keeps_focus_an_open_confirmation_and_a_copied_label", async () => {
    const { root, renderer } = mountRenderer();
    const rows = [rowOf("alpha"), rowOf("beta")];
    renderer.draw(listView(rows));
    const [alpha, beta] = [...root.querySelectorAll<HTMLElement>(".instance-row")];
    if (alpha === undefined || beta === undefined) throw new Error("no rows");
    const copy = press(buttonLabelled(beta, "Copy path"));
    await settle();

    renderer.draw(listView(rows, { revision: 2 }));

    expect(copy.textContent).toBe("Copied");
    expect(root.contains(copy)).toBe(true);
    expect(document.activeElement).toBe(copy);

    press(buttonLabelled(alpha, REMOVAL.label));
    const keep = buttonLabelled(alpha, REMOVAL.keep);

    renderer.draw(listView(rows, { revision: 3 }));

    expect(document.activeElement).toBe(keep);
    expect(alpha.querySelector<HTMLElement>(".removal-confirmation")?.hidden).toBe(false);
  });

  async function removeRow(root: HTMLElement, name: string): Promise<void> {
    const row = [...root.querySelectorAll<HTMLElement>(".instance-row")].find(
      (candidate) => candidate.querySelector(".instance-name")?.textContent === name,
    );
    if (row === undefined) throw new Error(`no row ${name}`);
    press(buttonLabelled(row, REMOVAL.label));
    press(buttonLabelled(row, REMOVAL.remove));
    await settle();
  }

  it("after_a_removal_focus_goes_to_the_next_row_else_the_previous_else_the_new_bodys_first_control", async () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([rowOf("alpha"), rowOf("beta"), rowOf("gamma")]));
    const copyOf = (name: string) => {
      const row = [...root.querySelectorAll<HTMLElement>(".instance-row")].find(
        (candidate) => candidate.querySelector(".instance-name")?.textContent === name,
      );
      return row === undefined ? null : buttonLabelled(row, "Copy path");
    };

    await removeRow(root, "beta");
    renderer.draw(listView([rowOf("alpha"), rowOf("gamma")], { revision: 2 }));
    expect(document.activeElement).toBe(copyOf("gamma"));

    await removeRow(root, "gamma");
    renderer.draw(listView([rowOf("alpha")], { revision: 3 }));
    expect(document.activeElement).toBe(copyOf("alpha"));

    await removeRow(root, "alpha");
    renderer.draw(viewOf(FIRST_USE, { revision: 4 }));
    expect(document.activeElement).toBe(buttonLabelled(root, FIRST_USE.choose));
  });

  it("removing_the_first_row_focuses_the_next_one", async () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([rowOf("alpha"), rowOf("beta")]));
    await removeRow(root, "alpha");

    renderer.draw(listView([rowOf("beta")], { revision: 2 }));

    const [beta] = root.querySelectorAll<HTMLElement>(".instance-row");
    expect(document.activeElement).toBe(beta && buttonLabelled(beta, "Copy path"));
  });

  // CP-27 holds on the real page, where main.ts draws on the document body itself: hiding the
  // confirmation drops focus to the body, and the body is inside that root.
  it("removing_the_first_row_focuses_the_next_one_when_the_renderer_draws_on_the_body", async () => {
    const root = document.body;
    const renderer = createRenderer(root, fakeBridge(), createMotion(window));
    renderer.draw(listView([rowOf("alpha"), rowOf("beta")]));
    await removeRow(root, "alpha");

    renderer.draw(listView([rowOf("beta")], { revision: 2 }));

    const [beta] = root.querySelectorAll<HTMLElement>(".instance-row");
    expect(document.activeElement).toBe(beta && buttonLabelled(beta, "Copy path"));
  });

  it("removing_the_only_instance_lands_focus_on_choose_an_instance_folder", async () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([rowOf("alpha")]));
    await removeRow(root, "alpha");

    renderer.draw(viewOf(FIRST_USE, { revision: 2 }));

    expect(document.activeElement).toBe(buttonLabelled(root, "Choose an instance folder…"));
  });

  it("a_row_that_leaves_while_focus_is_elsewhere_does_not_pull_focus_away", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([rowOf("alpha"), rowOf("beta"), rowOf("gamma")]));
    const [alpha] = root.querySelectorAll<HTMLElement>(".instance-row");
    const alphaCopy = alpha && buttonLabelled(alpha, "Copy path");
    alphaCopy?.focus();

    renderer.draw(listView([rowOf("alpha"), rowOf("gamma")], { revision: 2 }));

    expect(document.activeElement).toBe(alphaCopy);
  });
});

describe("the notice and the list status", () => {
  it("a_notice_leads_whichever_body_shows", () => {
    const { root, renderer } = mountRenderer();
    const leads = (notice: Element | null, body: Element | null): boolean =>
      notice !== null &&
      body !== null &&
      Boolean(notice.compareDocumentPosition(body) & Node.DOCUMENT_POSITION_FOLLOWING);

    renderer.draw(viewOf(FIRST_USE, { notice: NOTICE }));
    expect(leads(root.querySelector(".notice"), root.querySelector(".setup-panel"))).toBe(true);

    renderer.draw(listView([rowOf("alpha")], { notice: NOTICE, revision: 2 }));
    expect(leads(root.querySelector(".notice"), root.querySelector(".project-list"))).toBe(true);
  });

  it("closing_the_notice_makes_it_go_when_the_next_view_carries_none", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(FIRST_USE, { notice: NOTICE }));
    renderer.draw(viewOf(FIRST_USE, { revision: 2 }));
    expect(root.querySelector(".notice")).toBeNull();
  });

  it("a_notice_kept_between_views_keeps_its_node", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(FIRST_USE, { notice: NOTICE }));
    const notice = root.querySelector(".notice");

    renderer.draw(viewOf(FIRST_USE, { notice: NOTICE, revision: 2 }));

    expect(root.querySelector(".notice")).toBe(notice);
  });

  it("the_list_status_line_shows_above_the_body_and_goes_when_the_view_drops_it", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([rowOf("alpha")], { list_status: "Could not save the change." }));
    expect(root.querySelector(".list-status")?.textContent).toBe("Could not save the change.");

    renderer.draw(listView([rowOf("alpha")], { revision: 2 }));
    expect(root.querySelector(".list-status")).toBeNull();
  });
});

describe("what the page offers", () => {
  it("no_view_makes_the_page_offer_a_move_or_an_answer_field", () => {
    const { root, renderer } = mountRenderer();
    const allowed = new Set([
      "Check again",
      "Choose an instance folder…",
      "Choose KensaiApp's folder…",
      "Copy path",
      "Copy address",
      "Close notice",
      REMOVAL.label,
      REMOVAL.keep,
      REMOVAL.remove,
      CONTROLS.pause_motion,
    ]);
    const views = [
      viewOf(CHECKING),
      viewOf(MISSING_TOOLS),
      viewOf(FIRST_USE, { notice: NOTICE }),
      viewOf(CORE_CHOOSING),
      listView([rowOf("alpha"), rowOf("beta", { missing: "Missing" })], { notice: NOTICE }),
    ];

    views.forEach((view, index) => {
      renderer.draw({ ...view, revision: index + 1 });
      expect(root.querySelector("input, textarea, select")).toBeNull();
      for (const button of root.querySelectorAll("button")) {
        expect(allowed.has(button.textContent ?? "")).toBe(true);
      }
    });
  });
});
