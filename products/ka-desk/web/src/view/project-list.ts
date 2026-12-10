import type { Row, View } from "../bridge";
import { arrange, drawStatusLines, makeElement } from "./element";
import type { BodyPanel } from "./panel";
import { createProjectField } from "./project-field";
import { createRemoval, type RemovalControl } from "./removal";
import { createPathLine, type Surface } from "./shared-controls";

/** The project list, which also says where focus goes for a row. */
export type ProjectListPanel = BodyPanel & {
  /** The first control of the row for this instance id, or null when no row has it. */
  rowControl: (id: string) => HTMLElement | null;
};

type RowControl = {
  element: HTMLElement;
  /** Takes the words of a newer view of this instance's row. */
  update: (row: Row) => void;
};

/**
 * One listed instance. Its identity is its folder, so the row keeps its folder's path line for as
 * long as it lives; what a newer view changes is only the words around it.
 */
function createRow(surface: Surface, view: View, row: Row): RowControl {
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "li", "instance-row");
  const head = makeElement(doc, "div", "row-head");
  const name = makeElement(doc, "h2", "instance-name");
  const projects = makeElement(doc, "p", "projects-line");
  const path = createPathLine(
    surface,
    view.controls,
    row.path,
    { instance_path: row.id },
    row.copy_path_name,
  );
  const removal: RemovalControl = createRemoval(surface, row.id, row.removal);
  const field = createProjectField(surface, row.id);
  head.append(name);
  element.append(head, path, projects, removal.element);

  const update = (next: Row): void => {
    name.textContent = next.name;
    projects.textContent = next.projects_line;
    removal.update(next.removal);
    if (next.field === undefined) field.element.remove();
    else {
      field.update(next);
      if (field.element.parentElement === null)
        element.insertBefore(field.element, projects.nextSibling);
    }
    drawStatusLines(head, null, [["missing", next.missing]]);
    drawStatusLines(element, removal.element, [["no-core", next.no_core]]);
  };
  update(row);
  return { element, update };
}

/**
 * Draws the project list: one row per instance, in the order the view gives. The page decides
 * nothing about a row, "Missing" and the no-core line included: it draws what the row carries.
 * Returns null for a view whose body is not the project list.
 */
export function createProjectList(surface: Surface, view: View): ProjectListPanel | null {
  if (view.body.screen !== "project_list") return null;
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "section", "project-list");
  const list = makeElement(doc, "ul", "instances");
  element.append(list);
  const rows = new Map<string, RowControl>();

  const draw = (next: View): void => {
    if (next.body.screen !== "project_list") return;
    const drawn: HTMLElement[] = [];
    const kept = new Set<string>();
    for (const row of next.body.instances) {
      const existing = rows.get(row.id);
      const control = existing ?? createRow(surface, next, row);
      if (existing !== undefined) existing.update(row);
      rows.set(row.id, control);
      kept.add(row.id);
      drawn.push(control.element);
    }
    for (const [id, control] of rows) {
      if (kept.has(id)) continue;
      control.element.remove();
      rows.delete(id);
    }
    arrange(list, drawn);
  };
  draw(view);
  return {
    element,
    firstControl: () =>
      list.querySelector<HTMLElement>(".field-input") ?? list.querySelector<HTMLElement>("button"),
    panels: () => [...list.querySelectorAll<HTMLElement>(":scope > .instance-row")],
    update: draw,
    rowControl: (id) => rows.get(id)?.element.querySelector<HTMLElement>("button") ?? null,
  };
}
