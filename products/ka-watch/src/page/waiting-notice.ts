import type { Session } from "../fleet";
import { make } from "./element";

const BLOCKED = "Notifications are blocked in this browser";

/** The sessions that wait now and did not at the reading before. */
export function newlyWaiting(
  before: readonly Session[],
  now: readonly Session[],
): readonly Session[] {
  const waited = new Set(before.filter(({ state }) => state === "waiting").map(({ pid }) => pid));
  return now.filter(({ pid, state }) => state === "waiting" && !waited.has(pid));
}

export type WaitingNotice = {
  readonly element: HTMLElement;
  readonly update: (sessions: readonly Session[]) => void;
};

/**
 * Tells the owner, through the computer's own notifications, that a session has started to wait. The
 * browser allows them only after a click, so the element is the button that asks, until it is
 * answered. What already waits when the page opens is on the page, and is not announced.
 */
export function createWaitingNotice(open: (pid: number) => void): WaitingNotice {
  const element = make("span", "waiting-notice");
  let before: readonly Session[] | undefined;

  const announce = ({ pid, name, latest }: Session) => {
    // One tag for each session, so a newer notice takes the place of its older one.
    const notice = new Notification(`${name} is waiting for you`, {
      body: latest ?? "",
      tag: `ka-watch-${pid}`,
      requireInteraction: true,
    });
    notice.addEventListener("click", () => {
      window.focus();
      open(pid);
      notice.close();
    });
  };

  const show = () => {
    element.hidden = Notification.permission === "granted";
    if (Notification.permission === "denied") {
      element.replaceChildren(make("span", "chip", BLOCKED));
      return;
    }
    const button = make("button", "action", "Turn on notifications");
    button.type = "button";
    button.addEventListener("click", () => void Notification.requestPermission().then(show));
    element.replaceChildren(button);
  };
  show();

  return {
    element,
    update: (sessions) => {
      if (before !== undefined && Notification.permission === "granted") {
        newlyWaiting(before, sessions).forEach(announce);
      }
      before = sessions;
    },
  };
}
