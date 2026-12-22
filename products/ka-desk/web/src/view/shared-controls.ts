import type { Controls, CopyTarget, DeskBridge, Notice, View } from "../bridge";
import type { Motion } from "../motion/index";
import { logger } from "../logger";
import type { Announcer } from "./announcer";
import { makeElement } from "./element";
import { endedWith } from "./reply-outcome";

/** What every control here talks to: the core through the bridge, and the live region. */
export type Surface = { bridge: DeskBridge; announcer: Announcer; motion: Motion };

/** A view that carries the unreadable-setting notice. */
export type NoticeView = View & { notice: Notice };

type CopySpec = {
  label: string;
  copied: string;
  announcement: string;
  target: CopyTarget;
  /** The screen-reader name the words give the control, when the label alone is not enough. */
  name?: string;
};

function make<Tag extends keyof HTMLElementTagNameMap>(
  surface: Surface,
  tag: Tag,
  className: string,
  text?: string,
): HTMLElementTagNameMap[Tag] {
  return makeElement(surface.announcer.element.ownerDocument, tag, className, text);
}

/** Runs a call whose answer the page does not read; a rejection is logged once and goes no further. */
export function reportFailure(what: string, error: unknown): void {
  logger.error(what, { reason: error instanceof Error ? error.message : String(error) });
}

function createCopyControl(surface: Surface, spec: CopySpec): HTMLButtonElement {
  const button = make(surface, "button", "copy-control", spec.label);
  button.type = "button";
  const showLabel = (): void => {
    button.textContent = spec.label;
    if (spec.name !== undefined) button.setAttribute("aria-label", spec.name);
  };
  showLabel();

  button.addEventListener("click", () => {
    surface.bridge.copyPath(spec.target).then(
      (reply) => {
        if (!endedWith(reply, "done")) return;
        button.textContent = spec.copied;
        button.removeAttribute("aria-label");
        surface.announcer.announce(spec.announcement);
      },
      (error: unknown) => reportFailure("a copy failed", error),
    );
  });
  button.addEventListener("blur", showLabel);
  button.addEventListener("pointerleave", showLabel);
  return button;
}

/** A path in a monospaced line, with the control that copies it. */
export function createPathLine(
  surface: Surface,
  controls: Controls,
  path: string,
  target: CopyTarget,
  name?: string,
): HTMLElement {
  const line = make(surface, "div", "path-line");
  line.append(
    make(surface, "code", "path", path),
    createCopyControl(surface, {
      label: controls.copy_path,
      copied: controls.copied,
      announcement: controls.path_copied,
      target,
      ...(name === undefined ? {} : { name }),
    }),
  );
  return line;
}

/** KensaiApp's address as a link that hands it to the browser, beside its own copy control. */
export function createAddress(surface: Surface, view: View): HTMLElement {
  const address = make(surface, "span", "address");
  const link = make(surface, "a", "address-link", view.kensaiapp_address);
  link.href = view.kensaiapp_address;

  const open = (): void => {
    surface.bridge.openKensaiAppHelp().catch((error: unknown) => {
      reportFailure("opening KensaiApp's address failed", error);
    });
  };
  link.addEventListener("click", (event) => {
    event.preventDefault();
    open();
  });
  // A link is activated by Enter alone; the screens promise Space too.
  link.addEventListener("keydown", (event) => {
    if (event.key !== " ") return;
    event.preventDefault();
    open();
  });

  address.append(
    link,
    createCopyControl(surface, {
      label: view.controls.copy_address,
      copied: view.controls.copied,
      announcement: view.controls.address_copied,
      target: "kensaiapp_address",
    }),
  );
  return address;
}

/** The notice: its message first, then its path with "Copy path", then the control that closes it. */
export function createNotice(surface: Surface, view: NoticeView): HTMLElement {
  const notice = make(surface, "section", "notice");
  const close = make(surface, "button", "notice-close", view.controls.close_notice);
  close.type = "button";
  close.addEventListener("click", () => {
    surface.bridge.readView(view.revision, "close_notice").catch((error: unknown) => {
      reportFailure("closing the notice failed", error);
    });
  });
  notice.append(
    make(surface, "p", "notice-message", view.notice.message),
    createPathLine(surface, view.controls, view.notice.path, "notice_path"),
    close,
  );
  return notice;
}

/** The line above the body that says a save did not hold, when the view carries one. */
export function createListStatus(surface: Surface, view: View): HTMLElement | null {
  if (view.list_status === undefined) return null;
  return make(surface, "p", "list-status", view.list_status);
}
