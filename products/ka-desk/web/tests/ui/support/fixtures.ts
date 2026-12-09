import { vi } from "vitest";
import type { Body, Controls, DeskBridge, Removal, Reply, Row, View } from "../../../src/bridge";

/** The address every fixture view carries; the page shows it as the view gives it. */
export const ADDRESS = "https://example.test/kensaiapp";

export const CONTROLS = {
  copy_path: "Copy path",
  copied: "Copied",
  copy_address: "Copy address",
  close_notice: "Close notice",
  path_copied: "Path copied",
  address_copied: "Address copied",
} as const satisfies Controls;

export const REMOVAL = {
  label: "Remove from the list",
  confirmation: "The folder is not touched.",
  keep: "Keep it",
  remove: "Remove it",
  removed_announcement: "Removed from the list",
} as const satisfies Removal;

/** A bridge whose seven members are checked mocks, each answering `done` unless a test says otherwise. */
export function fakeBridge(): {
  [Member in keyof DeskBridge]: ReturnType<typeof vi.fn<DeskBridge[Member]>>;
} {
  const done: Reply = { outcome: "done" };
  return {
    readView: vi.fn<DeskBridge["readView"]>().mockResolvedValue(done),
    addInstance: vi.fn<DeskBridge["addInstance"]>().mockResolvedValue(done),
    chooseInstanceCore: vi.fn<DeskBridge["chooseInstanceCore"]>().mockResolvedValue(done),
    removeInstance: vi.fn<DeskBridge["removeInstance"]>().mockResolvedValue(done),
    copyPath: vi.fn<DeskBridge["copyPath"]>().mockResolvedValue(done),
    openKensaiAppHelp: vi.fn<DeskBridge["openKensaiAppHelp"]>().mockResolvedValue(done),
    openProject: vi.fn<DeskBridge["openProject"]>().mockResolvedValue(done),
  } satisfies DeskBridge;
}

export function rowOf(name: string, extra: Partial<Row> = {}): Row {
  return {
    id: `/work/${name}`,
    name,
    path: `/work/${name}`,
    projects_line: "Projects cannot be listed yet",
    removal: REMOVAL,
    ...extra,
  };
}

export const FIRST_USE = {
  screen: "first_use",
  heading: "Add a KensaiApp instance",
  explanation: "An instance is a KensaiApp folder.",
  choose: "Choose an instance folder…",
  no_kensaiapp: "Get it from its repository.",
} as const satisfies Body;

/** A view of the given body; every test's own words are plain strings, never the published ones. */
export function viewOf(body: Body, extra: Partial<View> = {}): View {
  return {
    revision: 1,
    title: "A title",
    header: "KensaiApp",
    body,
    controls: CONTROLS,
    kensaiapp_address: ADDRESS,
    ...extra,
  };
}

export const MISSING_TOOLS = {
  screen: "missing_tools",
  message: "KensaiApp needs tools this Mac does not have.",
  tools: [
    { name: "Claude Code", how_to_get: "To get Claude Code, start at the repository." },
    { name: "uv", how_to_get: "To get uv, start at the repository." },
  ],
  check_again: "Check again",
} as const satisfies Body;

export const CHECKING = {
  screen: "checking_tools",
  message: "Checking for tools",
} as const satisfies Body;

export const LOOKING = {
  screen: "looking_for_core",
  instance_name: "alpha",
  message: "Looking for this instance's KensaiApp",
} as const satisfies Body;

export const CORE_CHOOSING = {
  screen: "core_choosing",
  instance: { id: "/work/alpha", name: "alpha" },
  message: "ka-desk cannot find KensaiApp for alpha.",
  choose: "Choose KensaiApp's folder…",
  removal: REMOVAL,
} as const satisfies Body;
