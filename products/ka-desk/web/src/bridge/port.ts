/**
 * The page's only way to the core. Every type here mirrors the core's JSON by field name: a field
 * renamed on one side compiles on both, and shows only when the page draws. The core owns the
 * words, the order and every decision; the page draws what it is given.
 */

/** A view's revision; each publish gives the next one. */
export type Revision = number;

/** What a `readView` asks the core to do before it answers. */
export type ViewAsk = "check_tools_again" | "close_notice" | "close_list";

/**
 * What `copyPath` copies: the page names a target, never a path or an address of its own. A
 * `shown_path` is a path the project view shows on one of its lines; the core copies it only when
 * the view does show it.
 */
export type CopyTarget =
  | "notice_path"
  | "kensaiapp_address"
  | { instance_path: string }
  | { shown_path: string };

/** How a command that gives no view ended. */
export type Outcome = "done" | "cancelled" | "refused" | "busy";

/** The unreadable-setting notice: what happened, and the path that follows it. */
export type Notice = { message: string; path: string };

/** The words of the controls every screen shares. */
export type Controls = {
  copy_path: string;
  copied: string;
  copy_address: string;
  close_notice: string;
  path_copied: string;
  address_copied: string;
  pause_motion: string;
  motion_paused: string;
  motion_reduced: string;
};

/** A needed tool that is missing, with where to start getting it. */
export type ToolEntry = { name: string; how_to_get: string };

/** An instance as a screen names it: its folder path, and the folder's last component. */
export type InstanceRef = { id: string; name: string };

/** The removal control and the words of its confirmation. */
export type Removal = {
  label: string;
  label_name?: string;
  confirmation: string;
  keep: string;
  remove: string;
  removed_announcement: string;
};

/** The parts of a project view, a closed set in the order the view lists them. */
export type PartKey = "waits" | "stands" | "next" | "walked";

/**
 * A change mark: the words that say something is new or updated, with their age. `key` stays the
 * same while only the age moves on, and differs once the mark is replaced.
 */
export type Mark = { readonly key: string; readonly text: string };

/** What kind of state a line's state word is. The core chooses it and the page only draws it. */
export type LineStateKind = "done" | "running";

/**
 * The state word beside a line's words, with its kind. The word is the core's, and the page draws
 * `text` as given, with `kind` on its chip.
 */
export type LineState = { readonly kind: LineStateKind; readonly text: string };

/**
 * One line of a part, with the lines nested under it; `path` is the path the line names,
 * `state` is the state word drawn beside the line's words, `marks_change` says the line reports
 * that the part's state changed, `mark` is the change mark drawn beside the line's words, and
 * `unseen` says the line is given to a screen reader and takes no room on screen; its mark is not
 * drawn, and only keys the stone it moves.
 */
export type Line = {
  key: string;
  text: string;
  path?: string;
  old?: string;
  readonly state?: LineState;
  lines?: Line[];
  marks_change?: boolean;
  unseen?: boolean;
  readonly mark?: Mark;
};

/** One part of a project view: its heading and its lines. */
export type Part = { key: PartKey; heading: string; lines: Line[] };

/**
 * The "Project name" field of an instance's row and the words its states show. `offered` says
 * whether the control is there to use; `withdrawn` is the line shown when it is not.
 */
export type ProjectField = {
  label: string;
  label_name?: string;
  open: string;
  open_name?: string;
  offered: boolean;
  withdrawn?: string;
  reading?: string;
  refusal?: string;
  unusable?: string;
};

/** The line that says which project is open now, on the instance it was opened under. */
export type OpenNow = { project: string; text: string };

/**
 * What kind of state the header's state words are: a count of what waits on the owner, a running
 * walk, or any other state. The core chooses it with the words, and the page only draws it.
 */
export type StateKind = "waiting_count" | "walk_running" | "other";

/** What an object of the scene stands for: a step, an open station, or a station still ahead. */
export type SceneKind = "stone" | "gate" | "post";

/**
 * One object of the scene; `key` is unique within its scene, `name` is the server's, and `running`
 * says the step it stands for is shown as running, and `done` says it is shown as done. `moves` is
 * present only in the view that first gives the stone its movement, and its value is the
 * movement's key (a mark key, never a word); a done stone has none.
 */
export type SceneObject = {
  readonly key: string;
  readonly kind: SceneKind;
  readonly name: string;
  readonly running?: boolean;
  readonly done?: boolean;
  readonly moves?: string;
  /** A stone's plain words, drawn on the stone; a gate and a post carry none. */
  readonly words?: string;
};

/** The scene behind the project view: its objects from near to far, and whether a path is drawn. */
export type Scene = { readonly path: boolean; readonly objects: readonly SceneObject[] };

/** One listed instance. */
export type Row = {
  id: string;
  name: string;
  path: string;
  missing?: string;
  projects_line: string;
  no_core?: string;
  copy_path_name?: string;
  removal: Removal;
  field?: ProjectField;
  open_now?: OpenNow;
};

/** What the window's body shows, tagged by screen. */
export type Body =
  | { screen: "checking_tools"; message: string }
  | {
      screen: "missing_tools";
      message: string;
      tools: ToolEntry[];
      check_again: string;
      looking?: string;
    }
  | {
      screen: "first_use";
      heading: string;
      explanation: string;
      choose: string;
      no_kensaiapp: string;
    }
  | { screen: "looking_for_core"; instance_name: string; message: string }
  | {
      screen: "core_choosing";
      instance: InstanceRef;
      message: string;
      kept_unusable?: string;
      refusal?: string;
      checking?: string;
      choose: string;
      removal: Removal;
    }
  | { screen: "project_list"; instances: Row[] }
  | {
      screen: "project_view";
      /** Changes only when another opening succeeds, including the same project again. */
      readonly open_serial: number;
      instance: InstanceRef;
      project: string;
      state: string;
      readonly state_kind: StateKind;
      readonly state_mark?: Mark;
      old?: string;
      lost?: string;
      reading_again?: string;
      parts: Part[];
      list: Row[];
      scene: Scene;
    };

/** One revision of everything the page shows. */
export type View = {
  revision: Revision;
  title: string;
  header: string;
  notice?: Notice;
  list_status?: string;
  body: Body;
  controls: Controls;
  kensaiapp_address: string;
  /** macOS asks for reduced motion. */
  reduced_motion: boolean;
};

/** What the core answers a command with: the view, or how the command ended. */
export type Reply = { view: View } | { outcome: Outcome };

/** The seven things the page may ask of the core, and nothing else (QC-26). */
export type DeskBridge = {
  readView: (after: Revision | null, ask: ViewAsk | null) => Promise<Reply>;
  addInstance: () => Promise<Reply>;
  chooseInstanceCore: (instance: string) => Promise<Reply>;
  removeInstance: (instance: string) => Promise<Reply>;
  copyPath: (target: CopyTarget) => Promise<Reply>;
  openKensaiAppHelp: () => Promise<Reply>;
  openProject: (instance: string, project: string) => Promise<Reply>;
};
