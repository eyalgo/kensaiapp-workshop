/**
 * The web composition root: the one module that names a bridge adapter. It picks the adapter by build
 * mode, starts the view feed with the renderer, and adds the font stylesheet after the first draw.
 * Each adapter is loaded by a dynamic `import()` behind the mode test, so the release page carries no
 * loopback adapter and the test page carries no Tauri one.
 */

import type { DeskBridge } from "./bridge";
import { startViewFeed } from "./bridge/view-feed";
import { addFontStylesheet } from "./font-stylesheet";
import { logger } from "./logger";
import { createMotion } from "./motion";
import { createRenderer } from "./view";

/** How long the feed waits after a failed call before it asks again. */
const RETRY_AFTER_MS = 1000;

/** The test build's page speaks to its own origin; the release page speaks to Tauri. */
async function chooseBridge(): Promise<DeskBridge> {
  if (import.meta.env.MODE === "test-bridge") {
    const { LoopbackBridge } = await import("./bridge/loopback");
    return new LoopbackBridge();
  }
  const { TauriBridge } = await import("./bridge/tauri");
  return new TauriBridge();
}

/** The feed's pause, a timer made here since the feed names none. */
function pause(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, RETRY_AFTER_MS));
}

/** Wires the bridge into the feed and the renderer, and hands the page over to them. */
async function start(): Promise<void> {
  const bridge = await chooseBridge();
  const renderer = createRenderer(document.body, bridge, createMotion(window));
  startViewFeed(
    bridge,
    (view) => {
      renderer.draw(view);
      addFontStylesheet(document);
    },
    pause,
  );
}

start().catch((error: unknown) => {
  logger.error("the page could not start", {
    reason: error instanceof Error ? error.message : String(error),
  });
});
