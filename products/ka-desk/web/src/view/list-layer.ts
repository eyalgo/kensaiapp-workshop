import type { DeskBridge, View } from "../bridge";
import { makeElement } from "./element";
import { createProjectList, type ProjectListPanel } from "./project-list";
import { reportFailure, type Surface } from "./shared-controls";

/** The project list as a layer below the banner, over the open project: the page's own state. */
export type ListLayer = {
  /** Put this in the document once, just below the banner; it holds the layer while one is open. */
  element: HTMLElement;
  /** Opens the layer from this banner button; the button is where focus returns to when it closes. */
  open: (view: View, opener: HTMLElement) => void;
  /** Takes a newer view: the open layer follows it, and goes when the project view has gone. */
  update: (view: View) => void;
};

/** What the layer needs of the page around it. */
export type LayerHooks = {
  /** Called when the layer opens (true) or goes (false), so the page can cover what is under it. */
  covering: (covered: boolean) => void;
  /** Hands focus into the project view, which is where it goes when a project opens from the layer. */
  focusProject: () => void;
};

type ProjectBody = Extract<View["body"], { screen: "project_view" }>;

/** The same view with the body's rows as the project list, which is what the layer draws. */
function asList(view: View, body: ProjectBody): View {
  return { ...view, body: { screen: "project_list", instances: body.list } };
}

/** Which project this is: a project that opens from the layer is a different one. */
function identityOf(body: ProjectBody): string {
  return `${body.instance.id}\n${body.project}`;
}

/**
 * Draws the layer, which exists only while it is open: its rows (and so each row's field and
 * open-now line) are built when it opens, so each field starts empty. Escape closes it, returns
 * focus to the button that opened it, and tells the core the list closed; opening it sends nothing
 * and changes nothing the core shows.
 */
export function createListLayer(root: HTMLElement, surface: Surface, hooks: LayerHooks): ListLayer {
  const doc = root.ownerDocument;
  const element = makeElement(doc, "div", "layer-slot");
  let current: { panel: ProjectListPanel; opener: HTMLElement; identity: string } | null = null;

  const dismiss = (): void => {
    current?.panel.element.closest(".list-layer")?.remove();
    current = null;
    hooks.covering(false);
  };

  // A project that opened from the layer closes it, and focus goes into the project view.
  const bridge: DeskBridge = {
    ...surface.bridge,
    openProject: async (instance, project) => {
      const reply = await surface.bridge.openProject(instance, project);
      if (current !== null && "outcome" in reply && reply.outcome === "done") {
        dismiss();
        hooks.focusProject();
      }
      return reply;
    },
  };
  const layered: Surface = { ...surface, bridge };

  root.addEventListener("keydown", (event) => {
    if (current === null || event.key !== "Escape" || event.defaultPrevented) return;
    event.preventDefault();
    const { opener } = current;
    dismiss();
    if (opener.isConnected) opener.focus();
    surface.bridge.readView(null, "close_list").catch((error: unknown) => {
      reportFailure("closing the project list failed", error);
    });
  });

  return {
    element,
    open(view, opener) {
      if (current !== null || view.body.screen !== "project_view") return;
      const panel = createProjectList(layered, asList(view, view.body));
      if (panel === null) return;
      const layer = makeElement(doc, "section", "list-layer");
      layer.append(panel.element);
      element.append(layer);
      current = { panel, opener, identity: identityOf(view.body) };
      hooks.covering(true);
      (panel.element.querySelector<HTMLElement>(".open-now") ?? panel.firstControl())?.focus();
    },
    update(view) {
      if (current === null) return;
      if (view.body.screen !== "project_view") {
        dismiss();
        return;
      }
      if (identityOf(view.body) !== current.identity) {
        dismiss();
        hooks.focusProject();
        return;
      }
      current.panel.update(asList(view, view.body));
    },
  };
}
