/** Layer 1: the loopback adapter posts each command to `/command` and returns the core's reply. */

import { describe, expect, it, vi } from "vitest";

import type { Reply } from "../../src/bridge";
import { LoopbackBridge } from "../../src/bridge/loopback";

function answering(reply: Reply) {
  return vi.fn((_url: string, _init: RequestInit) =>
    Promise.resolve(new Response(JSON.stringify(reply), { status: 200 })),
  );
}

function posted(fetcher: ReturnType<typeof answering>, call = 0): unknown {
  const body = fetcher.mock.calls[call]?.[1].body;
  return JSON.parse(typeof body === "string" ? body : "null");
}

describe("the loopback bridge", () => {
  it("posts each member's command tag and fields to /command", async () => {
    const fetcher = answering({ outcome: "done" });
    const bridge = new LoopbackBridge(fetcher);

    await bridge.readView(3, "close_notice");
    await bridge.readView(null, null);
    await bridge.addInstance();
    await bridge.chooseInstanceCore("/work/one");
    await bridge.removeInstance("/work/two");
    await bridge.copyPath({ instance_path: "/work/three" });
    await bridge.copyPath("notice_path");
    await bridge.openKensaiAppHelp();

    expect(fetcher.mock.calls.every(([url]) => url === "/command")).toBe(true);
    expect(fetcher.mock.calls.every(([, init]) => init.method === "POST")).toBe(true);
    expect(fetcher.mock.calls.map((_, call) => posted(fetcher, call))).toEqual([
      { command: "read_view", after: 3, ask: "close_notice" },
      { command: "read_view", after: null, ask: null },
      { command: "add_instance" },
      { command: "choose_instance_core", instance: "/work/one" },
      { command: "remove_instance", instance: "/work/two" },
      { command: "copy_path", target: { instance_path: "/work/three" } },
      { command: "copy_path", target: "notice_path" },
      { command: "open_kensaiapp_help" },
    ]);
  });

  it("names its content as JSON", async () => {
    const fetcher = answering({ outcome: "done" });

    await new LoopbackBridge(fetcher).addInstance();

    expect(fetcher.mock.calls[0]?.[1].headers).toEqual({ "Content-Type": "application/json" });
  });

  it("returns the reply's JSON", async () => {
    const fetcher = answering({ outcome: "cancelled" });

    expect(await new LoopbackBridge(fetcher).addInstance()).toEqual({ outcome: "cancelled" });
  });

  it("rejects with an Error when the reply is not ok", async () => {
    const fetcher = vi.fn(() => Promise.resolve(new Response("nope", { status: 500 })));

    const failure = new LoopbackBridge(fetcher).addInstance();

    await expect(failure).rejects.toBeInstanceOf(Error);
    await expect(failure).rejects.toThrow("500");
  });

  it("rejects with an Error when the reply is neither a view nor an outcome", async () => {
    const fetcher = vi.fn(() => Promise.resolve(new Response('{"other":1}', { status: 200 })));

    await expect(new LoopbackBridge(fetcher).addInstance()).rejects.toBeInstanceOf(Error);
  });

  it("rejects with an Error when the network fails", async () => {
    const fetcher = vi.fn(() => Promise.reject(new TypeError("offline")));

    await expect(new LoopbackBridge(fetcher).addInstance()).rejects.toBeInstanceOf(Error);
  });

  it("rejects with an Error when a non-Error is thrown", async () => {
    const fetcher = vi.fn(() => Promise.reject("refused"));

    await expect(new LoopbackBridge(fetcher).addInstance()).rejects.toBeInstanceOf(Error);
  });

  it("open_project_sends_the_command_with_instance_and_project_through_the_loopback_endpoint", async () => {
    const fetcher = answering({ outcome: "done" });

    await new LoopbackBridge(fetcher).openProject("/work/one", "my project  x");

    expect(posted(fetcher)).toEqual({
      command: "open_project",
      instance: "/work/one",
      project: "my project  x",
    });
  });

  it("copy_path_carries_a_shown_path_target", async () => {
    const fetcher = answering({ outcome: "done" });

    await new LoopbackBridge(fetcher).copyPath({ shown_path: "/work/one/a.md" });

    expect(posted(fetcher)).toEqual({
      command: "copy_path",
      target: { shown_path: "/work/one/a.md" },
    });
  });

  it("read_view_carries_the_close_list_ask", async () => {
    const fetcher = answering({ outcome: "done" });

    await new LoopbackBridge(fetcher).readView(null, "close_list");

    expect(posted(fetcher)).toEqual({ command: "read_view", after: null, ask: "close_list" });
  });
});
