/** Layer 1: the feed delivers the core's views in revision order, and logs a failure once. */

import { afterEach, describe, expect, it, vi } from "vitest";

import type { DeskBridge, Reply, View } from "../../src/bridge";
import { startViewFeed, type ViewFeed } from "../../src/bridge/view-feed";
import { logger } from "../../src/logger";

function viewAt(revision: number): View {
  return {
    revision,
    title: `Title ${revision}`,
    header: "Header",
    body: { screen: "checking_tools", message: "Checking" },
    controls: {
      copy_path: "Copy path",
      copied: "Copied",
      copy_address: "Copy address",
      close_notice: "Close",
      path_copied: "Path copied",
      address_copied: "Address copied",
      pause_motion: "Pause motion",
      motion_paused: "The pause is on",
      motion_reduced: "macOS asks for less motion",
    },
    kensaiapp_address: "https://example.test/",
    reduced_motion: true,
  };
}

/** A bridge whose `readView` answers each call from the script, then holds the next call open. */
function scriptedBridge(script: (Reply | Error)[]) {
  const readView = vi.fn((_after: number | null, _ask: string | null): Promise<Reply> => {
    const next = script.shift();
    if (next === undefined) return new Promise<Reply>(() => {});
    return next instanceof Error ? Promise.reject(next) : Promise.resolve(next);
  });
  const bridge = {
    readView,
    addInstance: vi.fn(),
    chooseInstanceCore: vi.fn(),
    removeInstance: vi.fn(),
    copyPath: vi.fn(),
    openKensaiAppHelp: vi.fn(),
    openProject: vi.fn(),
  } satisfies DeskBridge;
  return { bridge, readView };
}

let feed: ViewFeed | undefined;

afterEach(() => {
  feed?.stop();
  feed = undefined;
  vi.restoreAllMocks();
});

describe("the view feed", () => {
  it("delivers views in revision order", async () => {
    const { bridge } = scriptedBridge([
      { view: viewAt(1) },
      { view: viewAt(2) },
      { view: viewAt(3) },
    ]);
    const delivered: number[] = [];

    feed = startViewFeed(bridge, (view) => delivered.push(view.revision), vi.fn());

    await vi.waitFor(() => expect(delivered).toEqual([1, 2, 3]));
  });

  it("never delivers an older or an equal revision", async () => {
    const { bridge, readView } = scriptedBridge([
      { view: viewAt(2) },
      { view: viewAt(1) },
      { view: viewAt(2) },
      { view: viewAt(3) },
    ]);
    const delivered: number[] = [];

    feed = startViewFeed(bridge, (view) => delivered.push(view.revision), vi.fn());

    await vi.waitFor(() => expect(readView).toHaveBeenCalledTimes(5));
    expect(delivered).toEqual([2, 3]);
  });

  it("carries the last revision in each ask", async () => {
    const { bridge, readView } = scriptedBridge([{ view: viewAt(1) }, { view: viewAt(4) }]);

    feed = startViewFeed(bridge, vi.fn(), vi.fn());

    await vi.waitFor(() => expect(readView).toHaveBeenCalledTimes(3));
    expect(readView.mock.calls).toEqual([
      [null, null],
      [1, null],
      [4, null],
    ]);
  });

  it("logs a failure once, pauses, and asks again", async () => {
    const error = vi.spyOn(logger, "error").mockImplementation(() => {});
    const { bridge, readView } = scriptedBridge([new Error("no answer"), { view: viewAt(1) }]);
    const pause = vi.fn(() => Promise.resolve());
    const delivered: number[] = [];

    feed = startViewFeed(bridge, (view) => delivered.push(view.revision), pause);

    await vi.waitFor(() => expect(delivered).toEqual([1]));
    expect(error).toHaveBeenCalledTimes(1);
    expect(pause).toHaveBeenCalledTimes(1);
    expect(readView.mock.calls.slice(0, 2)).toEqual([
      [null, null],
      [null, null],
    ]);
  });

  it("treats an answer that carries no view as a failure", async () => {
    const error = vi.spyOn(logger, "error").mockImplementation(() => {});
    const { bridge } = scriptedBridge([{ outcome: "done" }, { view: viewAt(1) }]);
    const delivered: number[] = [];

    feed = startViewFeed(
      bridge,
      (view) => delivered.push(view.revision),
      () => Promise.resolve(),
    );

    await vi.waitFor(() => expect(delivered).toEqual([1]));
    expect(error).toHaveBeenCalledTimes(1);
  });

  it("asks no more once stopped", async () => {
    const { bridge, readView } = scriptedBridge([{ view: viewAt(1) }, { view: viewAt(2) }]);
    const delivered: number[] = [];
    feed = startViewFeed(
      bridge,
      (view) => {
        delivered.push(view.revision);
        feed?.stop();
      },
      vi.fn(),
    );

    await vi.waitFor(() => expect(delivered).toEqual([1]));
    expect(readView).toHaveBeenCalledTimes(1);
  });
});
