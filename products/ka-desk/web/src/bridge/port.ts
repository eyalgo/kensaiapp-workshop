/**
 * The page's only way to the core. Every type here mirrors the core's JSON by field name: a field
 * renamed on one side compiles on both, and shows only when the page draws. The core owns the
 * words, the order and every decision; the page draws what it is given.
 */

/** A view's revision; each publish gives the next one. */
export type Revision = number;

/** What a `readView` asks the core to do before it answers. */
export type ViewAsk = "check_tools_again" | "close_notice";

/** What `copyPath` copies: the page names a target, never a path or an address of its own. */
export type CopyTarget = "notice_path" | "kensaiapp_address" | { instance_path: string };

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
  | { screen: "project_list"; instances: Row[] };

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
};

/** What the core answers a command with: the view, or how the command ended. */
export type Reply = { view: View } | { outcome: Outcome };

/** The six things the page may ask of the core, and nothing else (QC-26). */
export type DeskBridge = {
  readView: (after: Revision | null, ask: ViewAsk | null) => Promise<Reply>;
  addInstance: () => Promise<Reply>;
  chooseInstanceCore: (instance: string) => Promise<Reply>;
  removeInstance: (instance: string) => Promise<Reply>;
  copyPath: (target: CopyTarget) => Promise<Reply>;
  openKensaiAppHelp: () => Promise<Reply>;
};
