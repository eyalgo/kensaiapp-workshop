import { logger } from "../logger";
import type { DeskBridge, Revision, View } from "./port";

/** A running feed; `stop` ends it after the call it is waiting on. */
export type ViewFeed = { stop: () => void };

/**
 * Follows the core's views: asks for the view past the last revision, hands each newer view to
 * `onView`, and asks again at once. A failed call is logged once and waited out through `pause`,
 * which the caller injects so the feed itself names no timer.
 */
export function startViewFeed(
  bridge: DeskBridge,
  onView: (view: View) => void,
  pause: () => Promise<void>,
): ViewFeed {
  let stopped = false;
  let last: Revision | null = null;

  const next = async (): Promise<void> => {
    const reply = await bridge.readView(last, null);
    if (stopped) return;
    if (!("view" in reply)) throw new Error("the core answered a read of the view with no view");
    if (last === null || reply.view.revision > last) {
      last = reply.view.revision;
      onView(reply.view);
    }
  };

  const run = async (): Promise<void> => {
    while (!stopped) {
      try {
        await next();
      } catch (error) {
        logger.error("the view feed failed", {
          reason: error instanceof Error ? error.message : String(error),
        });
        await pause();
      }
    }
  };
  void run();

  return {
    stop() {
      stopped = true;
    },
  };
}
