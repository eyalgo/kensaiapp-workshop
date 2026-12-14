import { afterEach, describe, expect, it, vi } from "vitest";
import { logger } from "../../src/logger";
import { buttonLabelled, press, settle } from "./support/dom";
import { fieldOf, partsWithStandingMarks, projectViewOf, rowOf } from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";

afterEach(() => {
  document.body.replaceChildren();
  vi.restoreAllMocks();
});

const ROW = rowOf("alpha", {
  field: fieldOf(),
  open_now: { project: "tracker18", text: "Open now: tracker18" },
});

function shown(extra: Parameters<typeof projectViewOf>[0] = {}) {
  const mounted = mountRenderer();
  mounted.renderer.draw(
    projectViewOf({ list: [ROW], ...extra }, { title: "tracker18 — Walk running" }),
  );
  return mounted;
}

function layerOf(root: HTMLElement): HTMLElement | null {
  return root.querySelector<HTMLElement>(".list-layer");
}

function removalOf(root: HTMLElement): HTMLElement {
  const line = [...root.querySelectorAll<HTMLElement>(".line")].find((item) =>
    item
      .querySelector(":scope > .line-text")
      ?.textContent?.startsWith("Something shown here before is no longer given · "),
  );
  if (line === undefined) throw new Error("no removal line");
  return line;
}

function buttons(root: HTMLElement): HTMLButtonElement[] {
  return [...root.querySelectorAll<HTMLButtonElement>(":scope > header .header-project button")];
}

function escape(): KeyboardEvent {
  const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
  (document.activeElement ?? document.body).dispatchEvent(event);
  return event;
}

function type(input: HTMLInputElement, text: string): void {
  input.focus();
  input.value = text;
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

describe("opening the layer", () => {
  it("either_header_button_opens_the_layer_with_empty_fields_and_focus_on_the_open_now_line", () => {
    const { root } = shown();

    for (const button of buttons(root)) {
      press(button);

      const layer = layerOf(root);
      expect(layer).not.toBeNull();
      const header = root.querySelector(":scope > header") as HTMLElement;
      expect(header.compareDocumentPosition(layer as HTMLElement)).toBe(
        Node.DOCUMENT_POSITION_FOLLOWING,
      );
      const input = layer?.querySelector("input") as HTMLInputElement;
      expect(input.value).toBe("");
      expect(document.activeElement).toBe(layer?.querySelector(".open-now"));
      expect(document.activeElement?.getAttribute("tabindex")).toBe("-1");

      type(input, "left behind");
      escape();
      expect(layerOf(root)).toBeNull();
    }
  });

  it("focus_goes_to_the_first_field_when_no_row_has_an_open_now_line", () => {
    const { root } = shown({ list: [rowOf("alpha", { field: fieldOf() })] });

    press(buttons(root)[0]);

    expect(document.activeElement).toBe(layerOf(root)?.querySelector("input"));
  });

  it("focus_goes_to_the_first_control_when_no_row_has_a_field", () => {
    const { root } = shown({ list: [rowOf("alpha")] });

    press(buttons(root)[0]);

    expect(document.activeElement).toBe(buttonLabelled(layerOf(root) as HTMLElement, "Copy path"));
  });

  it("the_field_and_the_open_now_line_exist_only_while_the_layer_is_open", () => {
    const { root } = shown();
    expect(root.querySelector(".open-now, .project-field, input")).toBeNull();

    press(buttons(root)[0]);
    expect(root.querySelector(".open-now")).not.toBeNull();
    escape();

    expect(root.querySelector(".open-now, .project-field, input")).toBeNull();
  });

  it("opening_the_layer_leaves_the_title_unchanged_and_sends_no_command", () => {
    const { root, bridge } = shown();

    press(buttons(root)[1]);

    expect(document.title).toBe("tracker18 — Walk running");
    for (const member of Object.values(bridge)) expect(member).not.toHaveBeenCalled();
  });

  it("the_project_view_under_the_layer_cannot_be_reached_while_it_is_open", () => {
    const { root } = shown();

    press(buttons(root)[0]);
    expect(root.querySelector<HTMLElement>(".body-slot")?.inert).toBe(true);
    escape();

    expect(root.querySelector<HTMLElement>(".body-slot")?.inert).toBe(false);
  });

  it("a_newer_view_updates_the_open_layer_without_clearing_what_was_typed", () => {
    const { root, renderer } = shown();
    press(buttons(root)[0]);
    const input = layerOf(root)?.querySelector("input") as HTMLInputElement;
    type(input, "tracker19");

    renderer.draw(
      projectViewOf(
        { list: [rowOf("alpha", { field: fieldOf({ reading: "Reading tracker19" }) })] },
        { revision: 2 },
      ),
    );

    expect(layerOf(root)?.querySelector("input")).toBe(input);
    expect(input.value).toBe("tracker19");
    expect(document.activeElement).toBe(input);
    expect(layerOf(root)?.querySelector(".field-reading")?.textContent).toBe("Reading tracker19");
  });
});

describe("closing the layer", () => {
  it("escape_closes_the_layer_returns_focus_to_the_opening_button_and_sends_close_list", () => {
    const { root, bridge } = shown();
    const opener = press(buttons(root)[1]);

    const event = escape();

    expect(layerOf(root)).toBeNull();
    expect(document.activeElement).toBe(opener);
    expect(bridge.readView).toHaveBeenCalledExactlyOnceWith(null, "close_list");
    expect(event.defaultPrevented).toBe(true);
  });

  it("escape_with_the_list_as_the_body_changes_nothing", () => {
    const { root, renderer, bridge } = mountRenderer();
    renderer.draw(listView([ROW]));
    const before = root.innerHTML;
    const focused = document.activeElement;

    const event = escape();

    expect(root.innerHTML).toBe(before);
    expect(document.activeElement).toBe(focused);
    expect(event.defaultPrevented).toBe(false);
    for (const member of Object.values(bridge)) expect(member).not.toHaveBeenCalled();
  });

  it("escape_that_closes_a_removal_confirmation_leaves_the_layer_open", () => {
    const { root, bridge } = shown();
    press(buttons(root)[0]);
    press(layerOf(root)?.querySelector(".removal-open"));

    escape();

    expect(layerOf(root)).not.toBeNull();
    expect(bridge.readView).not.toHaveBeenCalled();
  });

  it("a_failed_close_list_is_handled_through_the_logger_not_left_floating", async () => {
    const { root, bridge } = shown();
    bridge.readView.mockRejectedValue(new Error("the core is gone"));
    const logged = vi.spyOn(logger, "error").mockImplementation(() => undefined);
    const floating = vi.fn();
    window.addEventListener("unhandledrejection", floating);
    press(buttons(root)[0]);

    escape();
    await settle();
    await settle();
    window.removeEventListener("unhandledrejection", floating);

    expect(logged).toHaveBeenCalledOnce();
    expect(floating).not.toHaveBeenCalled();
    expect(layerOf(root)).toBeNull();
  });

  it("a_body_that_is_no_longer_the_project_view_takes_the_layer_away", () => {
    const { root, renderer } = shown();
    press(buttons(root)[0]);

    renderer.draw(listView([ROW], { revision: 2 }));

    expect(layerOf(root)).toBeNull();
    expect(root.querySelector<HTMLElement>(".body-slot")?.inert).toBe(false);
  });
});

describe("opening a project from the layer", () => {
  it.each(["tracker18", "tracker19"])(
    "opening_%s_from_the_layer_moves_focus_into_the_project_view_and_never_to_body",
    async (project) => {
      const { root, renderer, bridge } = shown();
      bridge.openProject.mockResolvedValue({ outcome: "done" });
      press(buttons(root)[0]);
      const input = layerOf(root)?.querySelector("input") as HTMLInputElement;
      type(input, project);

      input.dispatchEvent(
        new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }),
      );
      await settle();
      expect(layerOf(root)).not.toBeNull();
      expect(document.activeElement).toBe(input);
      renderer.draw(
        projectViewOf({ open_serial: 2, project, list: [ROW] }, { revision: 2, title: project }),
      );

      expect(bridge.openProject).toHaveBeenCalledExactlyOnceWith("/work/alpha", project);
      expect(layerOf(root)).toBeNull();
      expect(document.activeElement).not.toBe(document.body);
      expect(root.querySelector(".project-view")?.contains(document.activeElement)).toBe(true);
      expect(document.activeElement).toBe(root.querySelector(".parts > .part > .lines > .line"));
    },
  );

  it.each(["done", "refused"] as const)(
    "a_refused_opening_with_reply_%s_leaves_the_layer_open_with_focus_in_the_field",
    async (outcome) => {
      const { root, renderer, bridge } = shown();
      bridge.openProject.mockResolvedValue({ outcome });
      press(buttons(root)[0]);
      const input = layerOf(root)?.querySelector("input") as HTMLInputElement;
      type(input, "nope");
      input.dispatchEvent(
        new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }),
      );
      await settle();

      renderer.draw(
        projectViewOf(
          { list: [rowOf("alpha", { field: fieldOf({ refusal: "No such project" }) })] },
          { revision: 2 },
        ),
      );

      expect(layerOf(root)).not.toBeNull();
      expect(input.value).toBe("nope");
      expect(document.activeElement).toBe(input);
    },
  );
});

it("same_project_success_closes_the_layer_without_replacing_standing_marks", async () => {
  const parts = partsWithStandingMarks();
  const { root, renderer, bridge } = shown({ parts });
  const station = root.querySelector(".line-mark");
  const removal = removalOf(root);
  expect(station).not.toBeNull();
  expect(removal).not.toBeNull();
  bridge.openProject.mockResolvedValue({ outcome: "done" });
  press(buttons(root)[0]);
  const input = layerOf(root)?.querySelector("input") as HTMLInputElement;
  type(input, "tracker18");
  input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  await settle();
  expect(layerOf(root)).not.toBeNull();
  renderer.draw(projectViewOf({ parts, open_serial: 2, list: [ROW] }, { revision: 2 }));
  expect(layerOf(root)).toBeNull();
  expect(root.querySelector(".project-view")?.contains(document.activeElement)).toBe(true);
  expect(document.activeElement).not.toBe(document.body);
  expect(root.querySelector(".line-mark")).toBe(station);
  expect(removalOf(root)).toBe(removal);
  expect(station?.textContent).toBe("New · 2 min ago");
  expect(removal?.textContent).toBe("Something shown here before is no longer given · 4 min ago");
  expect(bridge.openProject).toHaveBeenCalledExactlyOnceWith("/work/alpha", "tracker18");
});

it.each(["done", "refused"] as const)(
  "refresh_pending_and_refusal_keep_the_layer_field_and_stamps_%s",
  async (outcome) => {
    const { root, renderer, bridge } = shown({ parts: partsWithStandingMarks() });
    const station = root.querySelector(".line-mark");
    const removal = removalOf(root);
    bridge.openProject.mockResolvedValue({ outcome });
    press(buttons(root)[0]);
    const layer = layerOf(root) as HTMLElement;
    const input = layer.querySelector("input") as HTMLInputElement;
    type(input, "tracker18");
    layer.style.maxHeight = "80px";
    layer.style.overflow = "auto";
    layer.scrollTop = 20;
    expect(layer.scrollTop).toBeGreaterThan(0);
    const scroll = layer.scrollTop;
    let revision = 1;
    for (const field of [
      fieldOf(),
      fieldOf({ reading: "Reading tracker18" }),
      fieldOf({ refusal: "No such project" }),
    ]) {
      if (field.reading !== undefined) {
        input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
        await settle();
      }
      renderer.draw(
        projectViewOf(
          {
            parts: partsWithStandingMarks("3 min ago", "5 min ago"),
            list: [rowOf("alpha", { field })],
          },
          { revision: ++revision },
        ),
      );
      expect(layerOf(root)).toBe(layer);
      expect(layer.querySelector("input")).toBe(input);
      expect(input.value).toBe("tracker18");
      expect(document.activeElement).toBe(input);
      expect(layer.scrollTop).toBe(scroll);
      expect(root.querySelector(".line-mark")).toBe(station);
      expect(removalOf(root)).toBe(removal);
      expect(station?.textContent).toBe("New · 3 min ago");
      expect(removal?.textContent).toBe(
        "Something shown here before is no longer given · 5 min ago",
      );
    }
  },
);
