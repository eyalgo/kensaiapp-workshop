import type { DeskBridge, View } from "../bridge";
import type { Motion } from "../motion/index";
import { createAnnouncer } from "./announcer";
import { createHeader } from "./header";
import { createListLayer, identityOf } from "./list-layer";
import { makeElement } from "./element";
import type { BodyPanel } from "./panel";
import { createProjectList, type ProjectListPanel } from "./project-list";
import { createProjectView } from "./project-view";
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

/** Which screen a view opens: another body, or the project view showing another project. */
function openingOf(view: View): string {
  return view.body.screen === "project_view" ? identityOf(view.body) : view.body.screen;
}

/**
 * After a removal, focus goes to the next row, else the previous row. It moves only when focus fell
 * out of the page with the row, so a row that leaves while the owner is elsewhere takes nothing.
 * Focus that fell lands on the document's body, which is the root itself when the page draws there.
 */
function focusAfterRemoval(
  root: HTMLElement,
  list: ProjectListPanel,
  before: readonly string[],
  after: readonly string[],
): void {
  const active = root.ownerDocument.activeElement;
  const fell = active === null || active === root.ownerDocument.body;
  if (!fell && root.contains(active)) return;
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

/** The notice's drawing: it rebuilds the notice only when its words change, so a "Copied" label on its path outlives a new view. */
function noticeDrawer(surface: Surface, slot: HTMLElement): (view: View) => void {
  let key: string | null = null;
  return (view) => {
    if (view.notice === undefined) {
      key = null;
      slot.replaceChildren();
      return;
    }
    const next = `${view.notice.message}\n${view.notice.path}`;
    if (next === key) return;
    key = next;
    slot.replaceChildren(createNotice(surface, { ...view, notice: view.notice }));
  };
}

/** The line above the body that says a save did not hold: in the slot when the view carries one. */
function drawListStatus(surface: Surface, slot: HTMLElement, view: View): void {
  const status = createListStatus(surface, view);
  slot.replaceChildren(...(status === null ? [] : [status]));
}

/**
 * The page's renderer: it draws a view into `root` and changes only what the view changed. A body is
 * rebuilt only when its screen changes, so focus, an open confirmation and a "Copied" label survive a
 * new view of the same screen. A screen that opens has its panels enter. Text goes in with
 * `textContent` only.
 */
export function createRenderer(root: HTMLElement, bridge: DeskBridge, motion: Motion): Renderer {
  const doc = root.ownerDocument;
  const announcer = createAnnouncer(doc);
  const surface: Surface = { bridge, announcer, motion };
  let latest: View | null = null;
  const layer = createListLayer(root, surface, {
    covering: (covered) => {
      for (const slot of [noticeSlot, statusSlot, bodySlot]) slot.inert = covered;
    },
    focusProject: () => (shown?.panel.firstControl() ?? bodySlot).focus(),
  });
  const header = createHeader(doc, motion, (button) => {
    if (latest !== null) layer.open(latest, button);
  });
  const noticeSlot = makeElement(doc, "div", "notice-slot");
  const statusSlot = makeElement(doc, "div", "list-status-slot");
  const bodySlot = makeElement(doc, "main", "body-slot");
  root.append(header.element, layer.element, noticeSlot, statusSlot, bodySlot, announcer.element);
  let shown: Shown | null = null;
  let opened: string | null = null;
  let focusedOpening: string | null = null;
  const drawNotice = noticeDrawer(surface, noticeSlot);

  const drawBody = (view: View): void => {
    const screen = view.body.screen;
    if (shown?.screen === screen) {
      const before = shown.rowIds;
      shown.panel.update(view);
      shown.rowIds = rowIdsOf(view);
      if (shown.list !== null) focusAfterRemoval(root, shown.list, before, shown.rowIds);
      return;
    }
    const isProject = screen === "project_view";
    root.classList.toggle("project-reading-order", isProject);
    if (isProject) {
      root.insertBefore(header.element, announcer.element);
      root.insertBefore(layer.element, announcer.element);
    } else {
      root.prepend(header.element, layer.element);
    }
    const list = createProjectList(surface, view);
    const panel = list ?? createProjectView(surface, view) ?? createSetupPanel(surface, view);
    if (panel === null) return;
    bodySlot.replaceChildren(panel.element);
    shown = { screen, panel, list, rowIds: rowIdsOf(view) };
    if (screen !== "project_view") panel.firstControl()?.focus();
  };

  return {
    draw(view) {
      // Before anything is drawn, so a stopped page never draws a moving frame.
      motion.setReduced(view.reduced_motion);
      latest = view;
      doc.title = view.title;
      header.update(view);
      drawNotice(view);
      drawListStatus(surface, statusSlot, view);
      drawBody(view);
      layer.update(view);
      const focusToken =
        view.body.screen === "project_view"
          ? JSON.stringify([identityOf(view.body), view.body.open_serial])
          : null;
      if (focusToken !== focusedOpening) {
        focusedOpening = focusToken;
        if (focusToken !== null) shown?.panel.firstControl()?.focus();
      }
      const opening = openingOf(view);
      if (opening === opened) return;
      opened = opening;
      // Last, once focus has landed: the panel holding it enters differently.
      motion.enter(shown?.panel.panels() ?? []);
    },
  };
}
