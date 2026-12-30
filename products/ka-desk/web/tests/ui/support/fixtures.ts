import { vi } from "vitest";
import type {
  Body,
  Controls,
  DeskBridge,
  Line,
  Part,
  ProjectField,
  Removal,
  Reply,
  Row,
  Scene,
  SceneKind,
  View,
} from "../../../src/bridge";

/** The project view's body, on its own. */
export type ProjectViewBody = Extract<Body, { screen: "project_view" }>;

/** The address every fixture view carries; the page shows it as the view gives it. */
export const ADDRESS = "https://example.test/kensaiapp";

export const CONTROLS = {
  copy_path: "Copy path",
  copied: "Copied",
  copy_address: "Copy address",
  close_notice: "Close notice",
  path_copied: "Path copied",
  address_copied: "Address copied",
  pause_motion: "Pause motion",
  motion_paused: "The pause is on",
  motion_reduced: "macOS asks for less motion",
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
    // The `ui` project emulates reduced motion, so a fixture view says the same unless a test asks.
    reduced_motion: true,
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

/** The five parts of a project view, each with a heading and a line or two, nested where it nests. */
export const PARTS: readonly Part[] = [
  { key: "waits", heading: "Waiting on you", lines: [{ key: "w1", text: "Nothing waits" }] },
  {
    key: "running",
    heading: "Running now",
    lines: [
      {
        key: "run:a",
        text: "A change walk",
        lines: [{ key: "run:a:step", text: "Step: specs", path: "/work/alpha/state/a.json" }],
      },
    ],
  },
  { key: "stands", heading: "Where it stands", lines: [{ key: "s1", text: "No station is open" }] },
  { key: "next", heading: "What comes next", lines: [{ key: "n1", text: "Cannot be shown yet" }] },
  { key: "walked", heading: "Walked so far", lines: [{ key: "d1", text: "79 stations" }] },
];

/** A step line the core gives as done: its words, the state word `done` and the place line. */
export function doneLine(key: string, text: string, extra: Partial<Line> = {}): Line {
  return {
    key,
    text,
    state: { kind: "done", text: "done" },
    lines: [{ key: "place", text: "Its place in the chain can't be shown yet." }],
    ...extra,
  };
}

/** The in-flight scene of a change whose first step is done and whose next two are running. */
export const DONE_THEN_RUNNING: Scene = {
  path: true,
  objects: [
    { key: "stone-0", kind: "stone", name: "plan", done: true },
    { key: "stone-1", kind: "stone", name: "build", running: true },
    { key: "stone-2", kind: "stone", name: "review", running: true },
  ],
};

/** A scene of the named objects, near to far: the stones, then the gates, then the posts. */
export function sceneOf(
  names: {
    stones?: string[];
    /** The words of each stone, in the order of `stones`; a stone's name when not given. */
    stoneWords?: string[];
    gates?: string[];
    posts?: string[];
  } = {},
): Scene {
  const of = (kind: SceneKind, list: readonly string[] = []) =>
    list.map((name, index) => ({ key: `${kind}-${index}`, kind, name }));
  const stones = of("stone", names.stones).map((stone, index) => ({
    ...stone,
    words: names.stoneWords?.[index] ?? stone.name,
  }));
  const objects = [...stones, ...of("gate", names.gates), ...of("post", names.posts)];
  return { path: objects.length > 0, objects };
}

/** An open project's view body: its header state, its parts and the (empty) list layer rows. */
export function projectBody(extra: Partial<ProjectViewBody> = {}): ProjectViewBody {
  return {
    screen: "project_view",
    open_serial: 1,
    instance: { id: "/work/alpha", name: "alpha" },
    project: "tracker18",
    state: "Walk running",
    state_kind: "walk_running",
    parts: PARTS.map((part) => ({ ...part })),
    list: [rowOf("alpha")],
    scene: sceneOf(),
    ...extra,
  };
}

/** A view of the project view body. */
export function projectViewOf(
  extra: Partial<ProjectViewBody> = {},
  view: Partial<View> = {},
): View {
  return viewOf(projectBody(extra), view);
}

/** A row's "Project name" field as the core offers it, with the words a stub gives it. */
export function fieldOf(extra: Partial<ProjectField> = {}): ProjectField {
  return { label: "Project name", open: "Open the project", offered: true, ...extra };
}

/** Independent core-supplied stamps, with ages that can advance without renewing their keys. */
export function partsWithStandingMarks(stationAge = "2 min ago", removalAge = "4 min ago"): Part[] {
  return [
    {
      key: "running",
      heading: "Running now",
      lines: [
        { key: "change", text: "Change in flight: first" },
        {
          key: "changed-gone-11",
          text: `Something shown here before is no longer given · ${removalAge}`,
          marks_change: true,
        },
      ],
    },
    {
      key: "stands",
      heading: "Where the project stands",
      lines: [
        {
          key: "open-0",
          text: "Open station: Two",
          mark: { key: "mark-12", text: `New · ${stationAge}` },
        },
      ],
    },
  ];
}
