import type { DeskBridge, View } from "../bridge";
import { createAnnouncer } from "./announcer";
import { makeElement } from "./element";
import type { BodyPanel } from "./panel";
import { createProjectList, type ProjectListPanel } from "./project-list";
import { createSetupPanel } from "./setup-screens";
import { createListStatus, createNotice, type Surface } from "./shared-controls";

/** What the page is given a view to draw with. */
export type Renderer = { draw: (view: View) => void };

/** The body on screen: which screen it is, and the instance ids its rows carry, in order. */
type Shown = {
  screen: View["body"]["screen"];
  panel: BodyPanel;
  list: ProjectListPanel | null;
  rowIds: readonly string[];
};

function rowIdsOf(view: View): readonly string[] {
  return view.body.screen === "project_list" ? view.body.instances.map((row) => row.id) : [];
}

/**
 * After a removal, focus goes to the next row, else the previous row. It moves only when focus fell
 * out of the page with the row, so a row that leaves while the owner is elsewhere takes nothing.
 */
function focusAfterRemoval(
  root: HTMLElement,
  list: ProjectListPanel,
  before: readonly string[],
  after: readonly string[],
): void {
  const active = root.ownerDocument.activeElement;
  if (active !== null && root.contains(active)) return;
  const gone = before.findIndex((id) => !after.includes(id));
  if (gone < 0) return;
  const next = before.slice(gone + 1).find((id) => after.includes(id));
  const previous = before
    .slice(0, gone)
    .reverse()
    .find((id) => after.includes(id));
  const target = next ?? previous;
  if (target !== undefined) list.rowControl(target)?.focus();
}

/**
 * The page's renderer: it draws a view into `root` and changes only what the view changed. A body is
 * rebuilt only when its screen changes, so focus, an open confirmation and a "Copied" label survive a
 * new view of the same screen. Text goes in with `textContent` only.
 */
export function createRenderer(root: HTMLElement, bridge: DeskBridge): Renderer {
  const doc = root.ownerDocument;
  const announcer = createAnnouncer(doc);
  const surface: Surface = { bridge, announcer };
  const banner = makeElement(doc, "header", "banner");
  const header = makeElement(doc, "h1", "header");
  banner.append(header);
  const noticeSlot = makeElement(doc, "div", "notice-slot");
  const statusSlot = makeElement(doc, "div", "list-status-slot");
  const bodySlot = makeElement(doc, "main", "body-slot");
  root.append(banner, noticeSlot, statusSlot, bodySlot, announcer.element);

  let shown: Shown | null = null;
  let noticeKey: string | null = null;

  const drawNotice = (view: View): void => {
    if (view.notice === undefined) {
      noticeKey = null;
      noticeSlot.replaceChildren();
      return;
    }
    // Rebuilt only when its words change: a "Copied" label on its path must outlive a new view.
    const key = `${view.notice.message}\n${view.notice.path}`;
    if (key === noticeKey) return;
    noticeKey = key;
    noticeSlot.replaceChildren(createNotice(surface, { ...view, notice: view.notice }));
  };

  const drawBody = (view: View): void => {
    const screen = view.body.screen;
    if (shown?.screen === screen) {
      const before = shown.rowIds;
      shown.panel.update(view);
      shown.rowIds = rowIdsOf(view);
      if (shown.list !== null) focusAfterRemoval(root, shown.list, before, shown.rowIds);
      return;
    }
    const list = createProjectList(surface, view);
    const panel = list ?? createSetupPanel(surface, view);
    if (panel === null) return;
    bodySlot.replaceChildren(panel.element);
    shown = { screen, panel, list, rowIds: rowIdsOf(view) };
    panel.firstControl()?.focus();
  };

  return {
    draw(view) {
      doc.title = view.title;
      header.textContent = view.header;
      drawNotice(view);
      const status = createListStatus(surface, view);
      statusSlot.replaceChildren(...(status === null ? [] : [status]));
      drawBody(view);
    },
  };
}
