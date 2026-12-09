/** Layer 1: the Tauri adapter invokes each command by name with its typed arguments. */

import { describe, expect, it, vi } from "vitest";

import type { Reply } from "../../src/bridge";
import { TauriBridge } from "../../src/bridge/tauri";

function answering(reply: Reply) {
  return vi.fn((_name: string, _args?: Record<string, unknown>) => Promise.resolve(reply));
}

describe("the Tauri bridge", () => {
  it("invokes each member's command name with its typed arguments", async () => {
    const invoke = answering({ outcome: "done" });
    const bridge = new TauriBridge(invoke);

    await bridge.readView(3, "check_tools_again");
    await bridge.addInstance();
    await bridge.chooseInstanceCore("/work/one");
    await bridge.removeInstance("/work/two");
    await bridge.copyPath({ instance_path: "/work/three" });
    await bridge.openKensaiAppHelp();

    expect(invoke.mock.calls).toEqual([
      ["read_view", { after: 3, ask: "check_tools_again" }],
      ["add_instance", undefined],
      ["choose_instance_core", { instance: "/work/one" }],
      ["remove_instance", { instance: "/work/two" }],
      ["copy_path", { target: { instance_path: "/work/three" } }],
      ["open_kensaiapp_help", undefined],
    ]);
  });

  it("returns the reply typed", async () => {
    const invoke = answering({ outcome: "refused" });

    expect(await new TauriBridge(invoke).addInstance()).toEqual({ outcome: "refused" });
  });

  it("rejects with an Error when the invoke rejects with a string", async () => {
    const invoke = vi.fn(() => Promise.reject("the command failed"));

    const failure = new TauriBridge(invoke).addInstance();

    await expect(failure).rejects.toBeInstanceOf(Error);
    await expect(failure).rejects.toThrow("the command failed");
  });

  it("rejects with an Error when the reply is neither a view nor an outcome", async () => {
    const invoke = vi.fn(() => Promise.resolve({ other: 1 }));

    await expect(new TauriBridge(invoke).addInstance()).rejects.toBeInstanceOf(Error);
  });

  it("open_project_sends_the_command_with_instance_and_project_through_invoke", async () => {
    const invoke = answering({ outcome: "done" });

    await new TauriBridge(invoke).openProject("/work/one", "my project  x");

    expect(invoke.mock.calls).toEqual([
      ["open_project", { instance: "/work/one", project: "my project  x" }],
    ]);
  });

  it("copy_path_carries_a_shown_path_target", async () => {
    const invoke = answering({ outcome: "done" });

    await new TauriBridge(invoke).copyPath({ shown_path: "/work/one/a.md" });

    expect(invoke.mock.calls).toEqual([
      ["copy_path", { target: { shown_path: "/work/one/a.md" } }],
    ]);
  });

  it("read_view_carries_the_close_list_ask", async () => {
    const invoke = answering({ outcome: "done" });

    await new TauriBridge(invoke).readView(null, "close_list");

    expect(invoke.mock.calls).toEqual([["read_view", { after: null, ask: "close_list" }]]);
  });
});
