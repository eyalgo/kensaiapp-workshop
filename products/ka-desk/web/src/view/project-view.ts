import type { Line, Part, View } from "../bridge";
import { arrange, createStatusMessage, makeElement } from "./element";
import type { BodyPanel } from "./panel";
import { createScene } from "./scene";
import { createPathLine, type Surface } from "./shared-controls";

type ProjectViewBody = Extract<View["body"], { screen: "project_view" }>;

/** One line on screen, which takes the words of a newer reading of the line with its key. */
type LineControl = { element: HTMLElement; update: (line: Line) => void };

/** The lines under one parent: they are kept by key, and a newer reading moves only what changed. */
type LineList = { element: HTMLElement; update: (lines: readonly Line[]) => void };

/** The control a line hands focus to: its own button when it has one, else the line itself. */
function focusTarget(element: Element): HTMLElement {
  return element.querySelector<HTMLElement>("button") ?? (element as HTMLElement);
}

function createLine(surface: Surface, view: View, line: Line): LineControl {
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "li", "line");
  element.tabIndex = -1;
  const text = makeElement(doc, "span", "line-text");
  const nested = createLineList(surface, view, "lines");
  let old: HTMLElement | null = null;
  let path: { shown: string; element: HTMLElement } | null = null;

  const update = (next: Line): void => {
    text.textContent = next.text;
    if (next.old === undefined) {
      old?.remove();
      old = null;
    } else {
      old ??= makeElement(doc, "span", "line-old");
      old.textContent = next.old;
    }
    if (next.path === undefined) {
      path?.element.remove();
      path = null;
    } else if (path?.shown !== next.path) {
      path?.element.remove();
      path = {
        shown: next.path,
        element: createPathLine(surface, view.controls, next.path, { shown_path: next.path }),
      };
    }
    const under = next.lines ?? [];
    nested.update(under);
    if (under.length === 0) nested.element.remove();
    arrange(
      element,
      [text, old, path?.element ?? null, under.length > 0 ? nested.element : null].filter(
        (child): child is HTMLElement => child !== null,
      ),
    );
  };
  update(line);
  return { element, update };
}

/**
 * Lines kept by key the way the project list keeps rows by id: a line that stays keeps its node,
 * its focus and a "Copied" label. When the line that held focus goes, focus goes to the line that
 * takes its place, and is never left on the page's body (CP-79). A change line that appears after
 * the first drawing is handed to motion to rise.
 */
function createLineList(surface: Surface, view: View, className: string): LineList {
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "ul", className);
  const kept = new Map<string, LineControl>();
  let hasDrawn = false;

  const update = (lines: readonly Line[]): void => {
    const present = new Set(lines.map((line) => line.key));
    const active = doc.activeElement;
    let handed: number | null = null;
    for (const [key, control] of kept) {
      if (present.has(key)) continue;
      if (active !== null && control.element.contains(active)) {
        handed = [...element.children].indexOf(control.element);
      }
      control.element.remove();
      kept.delete(key);
    }
    const drawn: HTMLElement[] = [];
    const changes: HTMLElement[] = [];
    for (const line of lines) {
      const existing = kept.get(line.key);
      const control = existing ?? createLine(surface, view, line);
      if (existing !== undefined) existing.update(line);
      else if (hasDrawn && line.marks_change === true) changes.push(control.element);
      kept.set(line.key, control);
      drawn.push(control.element);
    }
    arrange(element, drawn);
    hasDrawn = true;
    // Once in the page, so motion can tell whether the line sits in a panel still entering.
    for (const change of changes) surface.motion.rise(change);
    if (handed !== null) {
      const takes = drawn[Math.min(handed, drawn.length - 1)];
      if (takes !== undefined) focusTarget(takes).focus();
      else element.parentElement?.focus();
    }
  };
  return { element, update };
}

type PartControl = { element: HTMLElement; update: (part: Part) => void };

function createPart(surface: Surface, view: View, part: Part): PartControl {
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "section", "part");
  element.dataset["part"] = part.key;
  element.tabIndex = -1;
  const heading = makeElement(doc, "h2", "part-heading");
  const lines = createLineList(surface, view, "lines");
  element.append(heading, lines.element);
  const update = (next: Part): void => {
    heading.textContent = next.heading;
    lines.update(next.lines);
  };
  update(part);
  return { element, update };
}

/**
 * Draws an open project: the scene behind everything, its five parts with their nested lines, as
 * the view gives them, and the lost line and "Reading again" inside a live region so each is
 * announced. The page decides
 * nothing a journey rule decides, and draws no move control and no answer field. Returns null for a
 * view whose body is not the project view.
 */
export function createProjectView(surface: Surface, view: View): BodyPanel | null {
  if (view.body.screen !== "project_view") return null;
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "section", "project-view");
  element.tabIndex = -1;
  const region = makeElement(doc, "div", "project-status");
  region.setAttribute("role", "status");
  const partsList = makeElement(doc, "div", "parts");
  const scene = createScene(doc, view.body.scene, surface.motion);
  element.append(scene.element, region, partsList);
  const lost = createStatusMessage(doc, "lost");
  const again = createStatusMessage(doc, "reading-again");
  const parts = new Map<string, PartControl>();

  const draw = (next: View): void => {
    if (next.body.screen !== "project_view") return;
    const body: ProjectViewBody = next.body;
    lost(region, body.lost);
    again(region, body.reading_again);
    scene.update(body.scene);
    const drawn: HTMLElement[] = [];
    for (const part of body.parts) {
      const existing = parts.get(part.key);
      const control = existing ?? createPart(surface, next, part);
      if (existing !== undefined) existing.update(part);
      parts.set(part.key, control);
      drawn.push(control.element);
    }
    arrange(partsList, drawn);
  };
  draw(view);
  return {
    element,
    firstControl: () => element.querySelector<HTMLElement>("button") ?? element,
    panels: () => [...partsList.querySelectorAll<HTMLElement>(":scope > .part")],
    update: draw,
  };
}
