import { afterEach, describe, expect, it } from "vitest";
import { createRemoval } from "../../src/view/removal";
import { buttonLabelled, mount, press, settle } from "./support/dom";
import { REMOVAL } from "./support/fixtures";

afterEach(() => document.body.replaceChildren());

function confirmationOf(removal: HTMLElement): HTMLElement {
  const confirmation = removal.querySelector<HTMLElement>(".removal-confirmation");
  if (confirmation === null) throw new Error("no confirmation");
  return confirmation;
}

function addRemoval(id: string) {
  const mounted = mount();
  const removal = createRemoval(mounted.surface, id, REMOVAL);
  document.body.append(removal.element);
  return { ...mounted, removal: removal.element };
}

describe("the removal confirmation", () => {
  it("pressing_remove_from_the_list_opens_the_confirmation_in_place", () => {
    const { removal } = addRemoval("/work/alpha");
    expect(confirmationOf(removal).hidden).toBe(true);

    press(buttonLabelled(removal, REMOVAL.label));

    const confirmation = confirmationOf(removal);
    expect(confirmation.hidden).toBe(false);
    expect(confirmation.textContent).toContain(REMOVAL.confirmation);
    expect(removal.contains(confirmation)).toBe(true);
  });

  it("focus_is_on_the_choice_that_keeps_the_instance", () => {
    const { removal } = addRemoval("/work/alpha");
    press(buttonLabelled(removal, REMOVAL.label));
    expect(document.activeElement).toBe(buttonLabelled(removal, REMOVAL.keep));
  });

  it("escape_keeps_the_instance_and_makes_no_bridge_call", () => {
    const { bridge, removal } = addRemoval("/work/alpha");
    const opener = press(buttonLabelled(removal, REMOVAL.label));

    const escape = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    document.activeElement?.dispatchEvent(escape);

    expect(confirmationOf(removal).hidden).toBe(true);
    expect(document.activeElement).toBe(opener);
    expect(bridge.removeInstance).not.toHaveBeenCalled();
  });

  it("keep_closes_it_with_no_bridge_call", () => {
    const { bridge, removal } = addRemoval("/work/alpha");
    press(buttonLabelled(removal, REMOVAL.label));
    press(buttonLabelled(removal, REMOVAL.keep));

    expect(confirmationOf(removal).hidden).toBe(true);
    expect(bridge.removeInstance).not.toHaveBeenCalled();
  });

  it("confirming_calls_remove_instance_with_the_id_and_announces_the_removal", async () => {
    const { bridge, announcer, removal } = addRemoval("/work/alpha");
    press(buttonLabelled(removal, REMOVAL.label));
    press(buttonLabelled(removal, REMOVAL.remove));
    await settle();

    expect(bridge.removeInstance).toHaveBeenCalledExactlyOnceWith("/work/alpha");
    expect(announcer.element.textContent).toBe(REMOVAL.removed_announcement);
  });

  it("a_refused_removal_announces_nothing", async () => {
    const { bridge, announcer, removal } = addRemoval("/work/alpha");
    bridge.removeInstance.mockResolvedValue({ outcome: "refused" });
    press(buttonLabelled(removal, REMOVAL.label));
    press(buttonLabelled(removal, REMOVAL.remove));
    await settle();

    expect(announcer.element.textContent).toBe("");
    expect(confirmationOf(removal).hidden).toBe(true);
  });

  it("the_confirmation_is_keyed_by_instance_so_another_instance_is_unaffected", async () => {
    const mounted = mount();
    const first = createRemoval(mounted.surface, "/work/alpha", REMOVAL);
    const second = createRemoval(mounted.surface, "/work/beta", REMOVAL);
    document.body.append(first.element, second.element);

    press(buttonLabelled(first.element, REMOVAL.label));
    expect(confirmationOf(first.element).hidden).toBe(false);
    expect(confirmationOf(second.element).hidden).toBe(true);

    press(buttonLabelled(first.element, REMOVAL.remove));
    await settle();
    expect(mounted.bridge.removeInstance).toHaveBeenCalledExactlyOnceWith("/work/alpha");
    expect(confirmationOf(second.element).hidden).toBe(true);
  });

  it("the_confirmation_opens_on_the_core_choosing_screen_too", () => {
    const { removal } = addRemoval("/work/gamma");
    press(buttonLabelled(removal, REMOVAL.label));
    expect(confirmationOf(removal).hidden).toBe(false);
    expect(document.activeElement).toBe(buttonLabelled(removal, REMOVAL.keep));
  });

  it("a_new_view_updates_the_words_and_leaves_an_open_confirmation_open", () => {
    const mounted = mount();
    const removal = createRemoval(mounted.surface, "/work/alpha", REMOVAL);
    document.body.append(removal.element);
    press(buttonLabelled(removal.element, REMOVAL.label));

    removal.update({ ...REMOVAL, confirmation: "Another sentence.", keep: "Stay" });

    expect(confirmationOf(removal.element).hidden).toBe(false);
    expect(confirmationOf(removal.element).textContent).toContain("Another sentence.");
    expect(buttonLabelled(removal.element, "Stay")).not.toBeNull();
  });

  it("the_opening_control_carries_the_rows_screen_reader_name_when_the_view_gives_one", () => {
    const mounted = mount();
    const removal = createRemoval(mounted.surface, "/work/alpha", {
      ...REMOVAL,
      label_name: "Remove alpha from the list",
    });
    document.body.append(removal.element);

    const opener = buttonLabelled(removal.element, REMOVAL.label);
    expect(opener?.getAttribute("aria-label")).toBe("Remove alpha from the list");
  });
});
