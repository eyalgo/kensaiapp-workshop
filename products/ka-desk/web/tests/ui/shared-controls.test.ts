import { afterEach, describe, expect, it, vi } from "vitest";
import { createAnnouncer } from "../../src/view/announcer";
import {
  createAddress,
  createListStatus,
  createNotice,
  createPathLine,
} from "../../src/view/shared-controls";
import { ADDRESS, CONTROLS, FIRST_USE, fakeBridge, viewOf } from "./support/fixtures";

function mount() {
  const bridge = fakeBridge();
  const announcer = createAnnouncer(document);
  const surface = { bridge, announcer };
  document.body.replaceChildren(announcer.element);
  return { bridge, announcer, surface };
}

function press(element: Element | null): HTMLButtonElement {
  if (!(element instanceof HTMLButtonElement)) throw new Error("no button there");
  element.focus();
  element.click();
  return element;
}

const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

afterEach(() => document.body.replaceChildren());

describe("the notice", () => {
  const noticeView = {
    ...viewOf(FIRST_USE),
    notice: {
      message: "Could not read the saved list.",
      path: "/home/old/settings.unreadable-1.json",
    },
  };

  it("the_notice_leads_with_its_message_its_path_and_copy_path", () => {
    const { surface } = mount();
    const notice = createNotice(surface, noticeView);
    document.body.append(notice);

    const children = [...notice.children];
    expect(children[0]?.textContent).toBe("Could not read the saved list.");
    expect(notice.querySelector("code")?.textContent).toBe("/home/old/settings.unreadable-1.json");
    expect(notice.textContent).toContain(CONTROLS.copy_path);
  });

  it("closing_the_notice_sends_read_view_with_close_notice", () => {
    const { bridge, surface } = mount();
    const notice = createNotice(surface, noticeView);
    document.body.append(notice);

    const close = [...notice.querySelectorAll("button")].find(
      (b) => b.textContent === CONTROLS.close_notice,
    );
    press(close ?? null);

    expect(bridge.readView).toHaveBeenCalledExactlyOnceWith(noticeView.revision, "close_notice");
  });
});

describe("copy path", () => {
  it("copy_path_sends_the_target_and_reads_copied_until_blur_or_pointerleave", async () => {
    const { bridge, surface } = mount();
    const line = createPathLine(surface, CONTROLS, "/work/alpha", { instance_path: "/work/alpha" });
    document.body.append(line);

    const button = press(line.querySelector("button"));
    expect(bridge.copyPath).toHaveBeenCalledExactlyOnceWith({ instance_path: "/work/alpha" });
    await settle();
    expect(button.textContent).toBe(CONTROLS.copied);

    button.blur();
    expect(button.textContent).toBe(CONTROLS.copy_path);

    press(button);
    await settle();
    expect(button.textContent).toBe(CONTROLS.copied);
    button.dispatchEvent(new PointerEvent("pointerleave"));
    expect(button.textContent).toBe(CONTROLS.copy_path);
  });

  it("a_copy_is_announced_in_the_live_region_without_moving_focus", async () => {
    const { announcer, surface } = mount();
    const line = createPathLine(surface, CONTROLS, "/work/alpha", "notice_path");
    document.body.append(line);

    const button = press(line.querySelector("button"));
    await settle();

    expect(announcer.element.textContent).toBe(CONTROLS.path_copied);
    expect(announcer.element.getAttribute("aria-live")).toBe("polite");
    expect(document.activeElement).toBe(button);
  });

  it("a_refused_copy_leaves_the_label_unchanged", async () => {
    const { bridge, announcer, surface } = mount();
    bridge.copyPath.mockResolvedValue({ outcome: "refused" });
    const line = createPathLine(surface, CONTROLS, "/work/alpha", "notice_path");
    document.body.append(line);

    const button = press(line.querySelector("button"));
    await settle();

    expect(button.textContent).toBe(CONTROLS.copy_path);
    expect(announcer.element.textContent).toBe("");
  });

  it("the_path_is_drawn_as_text_in_a_monospaced_line", () => {
    const { surface } = mount();
    const markup = "<img src=x onerror=alert(1)>";
    const line = createPathLine(surface, CONTROLS, markup, "notice_path");
    document.body.append(line);

    expect(line.querySelector("code")?.textContent).toBe(markup);
    expect(line.querySelector("img")).toBeNull();
  });
});

describe("the address", () => {
  it("the_address_is_a_link_shown_in_full_with_its_own_copy_control", async () => {
    const { bridge, announcer, surface } = mount();
    const address = createAddress(surface, viewOf(FIRST_USE));
    document.body.append(address);

    const link = address.querySelector("a");
    expect(link?.textContent).toBe(ADDRESS);
    expect(link?.getAttribute("href")).toBe(ADDRESS);
    const copy = press(address.querySelector("button"));
    expect(copy.textContent).toBe(CONTROLS.copy_address);
    expect(bridge.copyPath).toHaveBeenCalledExactlyOnceWith("kensaiapp_address");
    await settle();
    expect(announcer.element.textContent).toBe(CONTROLS.address_copied);
  });

  it("activating_the_address_calls_open_kensaiapp_help_and_navigates_nowhere", () => {
    const { bridge, surface } = mount();
    const address = createAddress(surface, viewOf(FIRST_USE));
    document.body.append(address);
    const link = address.querySelector("a");

    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    link?.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    expect(bridge.openKensaiAppHelp).toHaveBeenCalledTimes(1);

    const space = new KeyboardEvent("keydown", { key: " ", bubbles: true, cancelable: true });
    link?.dispatchEvent(space);
    expect(space.defaultPrevented).toBe(true);
    expect(bridge.openKensaiAppHelp).toHaveBeenCalledTimes(2);
  });

  it("a_failed_call_is_logged_and_changes_nothing_on_the_page", async () => {
    const { bridge, surface } = mount();
    bridge.copyPath.mockRejectedValue(new Error("down"));
    const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
    const address = createAddress(surface, viewOf(FIRST_USE));
    document.body.append(address);

    const copy = press(address.querySelector("button"));
    await settle();

    expect(copy.textContent).toBe(CONTROLS.copy_address);
    expect(error).toHaveBeenCalledTimes(1);
    error.mockRestore();
  });
});

describe("the list status line", () => {
  it("the_list_status_line_shows_when_the_view_carries_one", () => {
    const { surface } = mount();
    expect(createListStatus(surface, viewOf(FIRST_USE))).toBeNull();

    const line = createListStatus(
      surface,
      viewOf(FIRST_USE, { list_status: "Could not save the change." }),
    );
    expect(line?.textContent).toBe("Could not save the change.");
  });
});
