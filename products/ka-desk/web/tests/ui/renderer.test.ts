import { page, userEvent } from "vitest/browser";
import "../../src/style.css";
import type { Motion } from "../../src/motion";
import type { Part } from "../../src/bridge";
import { afterEach, describe, expect, it, vi } from "vitest";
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

afterEach(() => {
  document.body.replaceChildren();
  document.body.classList.remove("project-reading-order");
});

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

const LEADING = "Nothing waits on you that ka-desk can show.";
function readingParts(): Part[] {
  return [
    { key: "waits", heading: "Waiting", lines: [{ key: "lead", text: LEADING }] },
    ...(["running", "stands", "next", "walked"] as const).map((key, index) => ({
      key,
      heading: key,
      lines: [{ key: `line-${index}`, text: `Reading ${index}`, path: `/fixture/${index}` }],
    })),
  ];
}
function leadingIn(root: ParentNode): HTMLElement {
  const lead = root.querySelector<HTMLElement>(".parts > .part > .lines > .line");
  if (lead === null) throw new Error("no supplied leading line");
  return lead;
}
function fullRing(target: HTMLElement): void {
  const style = getComputedStyle(target);
  expect(style.outlineWidth).toBe("3px");
  expect(style.outlineOffset).toBe("2px");
  expect(style.boxShadow).toContain("0px 0px 0px 2px");
  expect(style.transitionDuration).toBe("0s");
}

describe("the keyboard opening operation", () => {
  it("opening_reads_the_leading_line_before_entrance", () => {
    const bridge = fakeBridge();
    const root = document.createElement("div");
    document.body.append(root);
    const real = createMotion(window);
    let atEntrance: Element | null = null;
    const motion = {
      ...real,
      enter: vi.fn<Motion["enter"]>((panels) => {
        atEntrance = document.activeElement;
        real.enter(panels);
      }),
    } satisfies Motion;
    const renderer = createRenderer(root, bridge, motion);
    renderer.draw(projectViewOf({ parts: readingParts() }, { reduced_motion: false }));
    const lead = leadingIn(root);
    expect(document.activeElement).toBe(lead);
    expect(atEntrance).toBe(lead);
    expect(lead.tagName).toBe("LI");
    expect(lead.querySelector(".line-text")?.textContent).toBe(LEADING);
    expect(lead.tabIndex).toBe(-1);
    expect(lead.getAttribute("role")).toBeNull();
    expect(lead.querySelector("button")).toBeNull();
    expect(root.querySelectorAll(".project-view button")).toHaveLength(4);
  });

  it("opening_follows_supplied_order_without_inventing_a_stop", () => {
    for (const parts of [
      [{ key: "waits" as const, heading: "Empty", lines: [] }, ...readingParts().slice(1)],
      [
        {
          key: "waits" as const,
          heading: "No controls",
          lines: [{ key: "other", text: "Unmatched supplied words" }],
        },
      ],
      [{ key: "waits" as const, heading: "No lines", lines: [] }],
    ]) {
      const { root, renderer } = mountRenderer();
      renderer.draw(projectViewOf({ parts }));
      const first = root.querySelector(".parts > .part > .lines > .line");
      expect(document.activeElement).toBe(first ?? root.querySelector(".project-view"));
      expect(root.querySelector("[tabindex='1'], [role=button].line")).toBeNull();
      expect(root.querySelectorAll(".project-view button")).toHaveLength(parts.length > 1 ? 4 : 0);
    }
  });

  it.each([false, true])(
    "keyboard_follows_reading_controls_then_header_body_%s",
    async (bodyRoot) => {
      const root = bodyRoot ? document.body : document.createElement("div");
      if (!bodyRoot) document.body.append(root);
      const bridge = fakeBridge();
      const renderer = createRenderer(root, bridge, createMotion(window));
      renderer.draw(projectViewOf({ parts: readingParts() }));
      const lead = leadingIn(root);
      const controls = [
        ...root.querySelectorAll<HTMLElement>(".project-view button, .banner button"),
      ];
      expect(controls[0]?.closest(".project-view")).not.toBeNull();
      expect(document.activeElement).toBe(lead);
      await userEvent.keyboard("{Enter} ");
      expect(bridge.copyPath).not.toHaveBeenCalled();
      expect(bridge.openProject).not.toHaveBeenCalled();
      for (const control of controls) {
        await userEvent.tab();
        expect(document.activeElement).toBe(control);
      }
      for (const control of controls.slice(0, -1).reverse()) {
        await userEvent.tab({ shift: true });
        expect(document.activeElement).toBe(control);
      }
      expect(root.querySelector(".scene button, .scene [tabindex]")).toBeNull();
      const copies = [...root.querySelectorAll<HTMLButtonElement>(".project-view button")];
      for (const [index, control] of copies.entries()) {
        control.focus();
        await userEvent.keyboard(index % 2 === 0 ? "{Enter}" : " ");
        expect(bridge.copyPath).toHaveBeenLastCalledWith({ shown_path: `/fixture/${index}` });
      }
    },
  );

  it("a_reading_with_no_controls_tabs_directly_to_the_header", async () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf({ parts: readingParts().slice(0, 1) }));
    expect(document.activeElement).toBe(leadingIn(root));
    await userEvent.tab();
    expect(document.activeElement).toBe(root.querySelector(".banner button"));
  });

  it.each(["pointer", "keyboard"])(
    "the_complete_ring_is_visible_from_the_first_frame_%s",
    async (modality) => {
      await page.viewport(1280, 800);
      const { root, renderer } = mountRenderer();
      const opener = document.createElement("button");
      opener.textContent = "Fixture opener";
      document.body.prepend(opener);
      if (modality === "pointer") await userEvent.click(opener);
      else {
        opener.focus();
        await userEvent.keyboard("{Enter}");
      }
      renderer.draw(projectViewOf({ parts: readingParts() }, { reduced_motion: false }));
      const lead = leadingIn(root);
      expect(document.activeElement).toBe(lead);
      fullRing(lead);
      const panel = lead.closest<HTMLElement>(".part");
      if (panel === null) throw new Error("no panel");
      const [entrance] = panel.getAnimations();
      expect(entrance).toBeDefined();
      if (!(entrance?.effect instanceof KeyframeEffect)) throw new Error("no keyframe effect");
      const frames = entrance.effect.getKeyframes();
      expect(frames?.map((frame) => frame["opacity"])).toEqual([undefined, undefined]);
      expect(frames?.[0]?.["translate"]).toBe("0px 22px");
      expect(entrance?.effect?.getTiming()).toMatchObject({
        duration: 800,
        delay: 0,
        easing: "cubic-bezier(0.2, 0.7, 0.2, 1)",
      });
      expect(getComputedStyle(panel).opacity).toBe("1");
      const bounds = lead.getBoundingClientRect();
      const within = panel.getBoundingClientRect();
      expect(bounds.left - 5).toBeGreaterThanOrEqual(within.left);
      expect(bounds.right + 5).toBeLessThanOrEqual(within.right);
      for (const x of [bounds.left - 4, bounds.right + 4]) {
        const hit = document.elementFromPoint(x, bounds.top + bounds.height / 2);
        expect(hit !== null && (hit.contains(lead) || panel.contains(hit))).toBe(true);
      }
      const panels = [...root.querySelectorAll<HTMLElement>(".part")];
      for (const [index, next] of panels.entries()) {
        const animation = next.getAnimations()[0];
        expect(animation?.effect?.getTiming().delay).toBe(Math.min(index * 60, 300));
        if (!(animation?.effect instanceof KeyframeEffect)) throw new Error("no panel keyframes");
        if (next !== panel)
          expect(animation.effect.getKeyframes().map((frame) => frame["opacity"])).toEqual([
            "0",
            "1",
          ]);
      }
    },
  );

  it("first_input_finishes_entrance_and_still_acts", async () => {
    const { root, renderer, bridge } = mountRenderer();
    renderer.draw(projectViewOf({ parts: readingParts() }, { reduced_motion: false }));
    expect(document.activeElement).toBe(leadingIn(root));
    const entrances = [...root.querySelectorAll<HTMLElement>(".part")].flatMap((part) =>
      part.getAnimations(),
    );
    expect(entrances.length).toBeGreaterThan(0);
    await userEvent.tab();
    expect(document.activeElement).toBe(root.querySelector(".project-view button"));
    expect(entrances.every((animation) => animation.playState === "finished")).toBe(true);
    await userEvent.keyboard("{Enter}");
    expect(bridge.copyPath).toHaveBeenCalledExactlyOnceWith({ shown_path: "/fixture/0" });
  });

  it.each(["paused", "reduced"])(
    "pause_and_reduced_motion_preserve_the_opening_route_%s",
    async (mode) => {
      const root = document.createElement("div");
      document.body.append(root);
      const motion = createMotion(window);
      if (mode === "paused") motion.togglePaused();
      const renderer = createRenderer(root, fakeBridge(), motion);
      renderer.draw(
        projectViewOf({ parts: readingParts() }, { reduced_motion: mode === "reduced" }),
      );
      const lead = leadingIn(root);
      expect(document.activeElement).toBe(lead);
      fullRing(lead);
      expect(
        root
          .getAnimations({ subtree: true })
          .filter((animation) => animation.playState === "running"),
      ).toEqual([]);
      await userEvent.tab();
      expect(document.activeElement).toBe(root.querySelector(".project-view button"));
      renderer.draw(
        projectViewOf({ parts: readingParts() }, { revision: 2, reduced_motion: true }),
      );
      const active = document.activeElement;
      if (mode === "paused") motion.togglePaused();
      expect(document.activeElement).toBe(active);
      expect(
        root
          .getAnimations({ subtree: true })
          .filter((animation) => animation.playState === "running"),
      ).toEqual([]);
    },
  );

  it.each(["line", "copy"])(
    "ordinary_readings_keep_focus_scroll_and_node_identity_%s",
    async (target) => {
      await page.viewport(1000, 500);
      const { root, renderer } = mountRenderer();
      const parts = readingParts();
      parts[4] = {
        key: "walked",
        heading: "Long trail",
        lines: Array.from({ length: 80 }, (_, index) => ({
          key: `trail-${index}`,
          text: `Trail ${index}`,
        })),
      };
      renderer.draw(projectViewOf({ parts }, { reduced_motion: false }));
      const active =
        target === "line"
          ? leadingIn(root)
          : root.querySelector<HTMLElement>(".project-view button");
      if (active === null) throw new Error("no active target");
      active.focus();
      await userEvent.keyboard("{Shift}");
      window.scrollTo(0, 100);
      const scroll = window.scrollY;
      expect(scroll).toBeGreaterThan(0);
      for (const [index, extra] of [
        {},
        { lost: "Journey server for alpha cannot be reached." },
        { reading_again: "Reading alpha again." },
        {},
      ].entries()) {
        renderer.draw(
          projectViewOf(
            {
              ...extra,
              parts: parts.map((part) => ({
                ...part,
                lines: part.lines.map((line) => ({
                  ...line,
                  mark: { key: `mark-${line.key}`, text: `New · ${index} min ago` },
                })),
              })),
            },
            { revision: index + 2, reduced_motion: false },
          ),
        );
        expect(document.activeElement).toBe(active);
        expect(active.isConnected).toBe(true);
        expect(window.scrollY).toBe(scroll);
        expect(
          [...root.querySelectorAll<HTMLElement>(".part")].flatMap((part) => part.getAnimations()),
        ).toEqual([]);
      }
      window.scrollTo(0, 0);
    },
  );

  it("only_successful_openings_reset_project_focus", () => {
    const { root, renderer } = mountRenderer();
    const parts = readingParts();
    renderer.draw(projectViewOf({ parts }));
    const copy = root.querySelector<HTMLElement>(".project-view button");
    copy?.focus();
    const header = root.querySelector(".banner");
    renderer.draw(projectViewOf({ parts }, { revision: 2 }));
    expect(document.activeElement).toBe(copy);
    expect(root.querySelector(".banner")).toBe(header);
    renderer.draw(projectViewOf({ parts, project: "another" }, { revision: 3 }));
    expect(document.activeElement).toBe(leadingIn(root));
    copy?.focus();
    renderer.draw(
      projectViewOf(
        { parts, project: "another", instance: { id: "/fixture/beta", name: "beta" } },
        { revision: 4 },
      ),
    );
    expect(document.activeElement).toBe(leadingIn(root));
    copy?.focus();
    renderer.draw(
      projectViewOf(
        {
          parts,
          project: "another",
          instance: { id: "/fixture/beta", name: "beta" },
          open_serial: 2,
        },
        { revision: 5 },
      ),
    );
    expect(document.activeElement).toBe(leadingIn(root));
  });

  it("leaving_a_project_restores_setup_order_and_returning_focuses_the_leading_line", () => {
    const { root, renderer } = mountRenderer();
    const parts = readingParts();
    renderer.draw(projectViewOf({ parts }));
    const header = root.querySelector(".banner");
    const body = root.querySelector("main");
    if (header === null || body === null) throw new Error("missing page landmarks");
    expect(body.compareDocumentPosition(header) & Node.DOCUMENT_POSITION_FOLLOWING).not.toBe(0);

    renderer.draw(viewOf(FIRST_USE, { revision: 2 }));
    expect(root.classList.contains("project-reading-order")).toBe(false);
    expect(header.compareDocumentPosition(body) & Node.DOCUMENT_POSITION_FOLLOWING).not.toBe(0);
    expect(document.activeElement).toBe(buttonLabelled(root, FIRST_USE.choose));

    renderer.draw(projectViewOf({ parts }, { revision: 3 }));
    expect(document.activeElement).toBe(leadingIn(root));
    expect(root.classList.contains("project-reading-order")).toBe(true);
    expect(body.compareDocumentPosition(header) & Node.DOCUMENT_POSITION_FOLLOWING).not.toBe(0);
  });
});

it("status_events_announce_once_without_stealing_reading_focus", async () => {
  const { root, renderer } = mountRenderer();
  const parts = readingParts();
  renderer.draw(projectViewOf({ parts }));
  const active = leadingIn(root);
  expect(document.activeElement).toBe(active);
  const region = root.querySelector(".project-status");
  if (region === null) throw new Error("no project status");
  const messages: string[] = [];
  const observer = new MutationObserver(() => messages.push(region.textContent ?? ""));
  observer.observe(region, { subtree: true, childList: true, characterData: true });
  const lost = "Journey server for alpha cannot be reached.";
  const back = "Reading alpha again.";
  renderer.draw(projectViewOf({ parts, lost }, { revision: 2 }));
  await settle();
  expect(messages).toEqual([lost]);
  expect(document.activeElement).toBe(active);
  renderer.draw(projectViewOf({ parts, lost }, { revision: 3 }));
  await settle();
  expect(messages).toEqual([lost]);
  renderer.draw(projectViewOf({ parts, reading_again: back }, { revision: 4 }));
  await settle();
  expect(messages).toEqual([lost, back]);
  expect(document.activeElement).toBe(active);
  renderer.draw(
    projectViewOf(
      {
        parts: parts.map((part) => ({
          ...part,
          lines: part.lines.map((line) => ({
            ...line,
            text: line.text + " progress",
            mark: { key: "same", text: "New · 2 min ago" },
          })),
        })),
        reading_again: back,
      },
      { revision: 5 },
    ),
  );
  await settle();
  expect(messages).toEqual([lost, back]);
  expect(document.activeElement).toBe(active);
  expect(root.querySelectorAll(".project-view [role=status]")).toHaveLength(1);
  expect(root.querySelector(".parts [aria-live], .parts [role=status]")).toBeNull();
  observer.disconnect();
});
