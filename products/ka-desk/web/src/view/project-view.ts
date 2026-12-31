import type { Line, Mark, Part, View } from "../bridge";
import { createChangeMark } from "./change-mark";
import { arrange, createStatusMessage, makeElement } from "./element";
import type { BodyPanel } from "./panel";
import { createScene } from "./scene";
import { createPathLine, type Surface } from "./shared-controls";

type ProjectViewBody = Extract<View["body"], { screen: "project_view" }>;

/**
 * One line on screen, which takes the words of a newer reading of the line with its key, and
 * whether the view that gives it is lost.
 */
type LineControl = { element: HTMLElement; update: (line: Line, isLost: boolean) => void };

/**
 * The lines under one parent: they are kept by key, and a newer reading moves only what changed.
 * A view that is lost leaves the keys the list remembers as they were.
 */
type LineList = {
  element: HTMLElement;
  update: (lines: readonly Line[], isLost: boolean) => void;
};

/** Told of each element that newly shows a mark, with the mark's key. */
type OnNewMark = (element: HTMLElement, key: string) => void;

/**
 * The mark a line shows. A line for a screen reader alone shows none: its mark is there to tell
 * which stone moves, and the word beside the change's name tells the change to everyone.
 */
function shownMark(line: Line): Mark | undefined {
  return line.unseen === true ? undefined : line.mark;
}

/** The keys of every mark shown on these lines and the lines under them. */
function markKeys(lines: readonly Line[]): string[] {
  return lines.flatMap((line) => {
    const mark = shownMark(line);
    return [...(mark === undefined ? [] : [mark.key]), ...markKeys(line.lines ?? [])];
  });
}

/** The control a line hands focus to: its own button when it has one, else the line itself. */
function focusTarget(element: Element): HTMLElement {
  return element.querySelector<HTMLElement>("button") ?? (element as HTMLElement);
}

function createLine(
  surface: Surface,
  view: View,
  line: Line,
  isLost: boolean,
  onNewMark: OnNewMark,
): LineControl {
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "li", "line");
  element.dataset["lineKey"] = line.key;
  const text = makeElement(doc, "span", "line-text");
  const mark = createChangeMark(doc, "line-mark");
  const nested = createLineList(surface, view, "lines", onNewMark);
  let state: HTMLElement | null = null;
  let old: HTMLElement | null = null;
  let path: { shown: string; element: HTMLElement } | null = null;

  const update = (next: Line, isLost: boolean): void => {
    text.textContent = next.text;
    // A line not drawn is for a screen reader alone: no focus, no Tab stop, no live region.
    const isUnseen = next.unseen === true;
    element.classList.toggle("line-unseen", isUnseen);
    if (isUnseen) element.removeAttribute("tabindex");
    else element.tabIndex = -1;
    const nextMark = shownMark(next);
    const isNewlyMarked = mark.update(nextMark);
    if (nextMark === undefined) mark.element.remove();
    else if (isNewlyMarked) onNewMark(mark.element, nextMark.key);
    if (next.state === undefined) {
      state?.remove();
      state = null;
    } else {
      state ??= makeElement(doc, "span", "line-state");
      // Through `textContent` and `dataset`, so a word holding markup stays text (QC-18).
      state.textContent = next.state.text;
      state.dataset["stateKind"] = next.state.kind;
    }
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
    nested.update(under, isLost);
    nested.element.classList.toggle(
      "lines-unseen",
      under.every((one) => one.unseen === true),
    );
    if (under.length === 0) nested.element.remove();
    arrange(
      element,
      [
        text,
        state,
        nextMark === undefined ? null : mark.element,
        old,
        path?.element ?? null,
        under.length > 0 ? nested.element : null,
      ].filter((child): child is HTMLElement => child !== null),
    );
  };
  update(line, isLost);
  return { element, update };
}

/**
 * Lines kept by key the way the project list keeps rows by id: a line that stays keeps its node,
 * its focus and a "Copied" label. When the line that held focus goes, focus goes to the line that
 * takes its place, and is never left on the page's body (CP-79). A change line that appears after
 * the first drawing is handed to motion to rise, unless its key was among those the list drew in its
 * last update for a view that was not lost: a lost view takes lines away and its loss ends, and the
 * line that comes back is drawn again, not new.
 */
function createLineList(
  surface: Surface,
  view: View,
  className: string,
  onNewMark: OnNewMark,
): LineList {
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "ul", className);
  const kept = new Map<string, LineControl>();
  let hasDrawn = false;
  let lastKeys: ReadonlySet<string> = new Set();

  const update = (lines: readonly Line[], isLost: boolean): void => {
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
      const control = existing ?? createLine(surface, view, line, isLost, onNewMark);
      if (existing !== undefined) existing.update(line, isLost);
      else if (hasDrawn && line.marks_change === true && !lastKeys.has(line.key)) {
        changes.push(control.element);
      }
      kept.set(line.key, control);
      drawn.push(control.element);
    }
    arrange(element, drawn);
    hasDrawn = true;
    if (!isLost) lastKeys = present;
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

type PartControl = { element: HTMLElement; update: (part: Part, isLost: boolean) => void };

/** A part tells of no mark on its first drawing: those arrive with the part. */
function createPart(
  surface: Surface,
  view: View,
  part: Part,
  isLost: boolean,
  onNewMark: OnNewMark,
): PartControl {
  const doc = surface.announcer.element.ownerDocument;
  const element = makeElement(doc, "section", "part");
  element.dataset["part"] = part.key;
  element.tabIndex = -1;
  const heading = makeElement(doc, "h2", "part-heading");
  let hasDrawn = false;
  const lines = createLineList(surface, view, "lines", (marked, key) => {
    if (hasDrawn) onNewMark(marked, key);
  });
  element.append(heading, lines.element);
  const update = (next: Part, isLost: boolean): void => {
    heading.textContent = next.heading;
    lines.update(next.lines, isLost);
  };
  update(part, isLost);
  hasDrawn = true;
  return { element, update };
}

/**
 * Draws an open project: the scene behind everything, its four parts with their nested lines, as
 * the view gives them, and the lost line and "Reading again" inside a live region so each is
 * announced. A change mark
 * rises when it is newly shown and its key was nowhere on the view just before, so a mark that only
 * moved to another line stays still. The page decides nothing a journey rule decides, and draws no
 * move control and no answer field. Returns null for a view whose body is not the project view.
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
  let shownMarks: ReadonlySet<string> = new Set();
  let rising: HTMLElement[] = [];
  const onNewMark: OnNewMark = (marked, key) => {
    if (!shownMarks.has(key)) rising.push(marked);
  };

  const draw = (next: View): void => {
    if (next.body.screen !== "project_view") return;
    const body: ProjectViewBody = next.body;
    lost(region, body.lost);
    again(region, body.reading_again);
    scene.update(body.scene);
    const drawn: HTMLElement[] = [];
    for (const part of body.parts) {
      const existing = parts.get(part.key);
      const isLost = body.lost !== undefined;
      const control = existing ?? createPart(surface, next, part, isLost, onNewMark);
      if (existing !== undefined) existing.update(part, isLost);
      parts.set(part.key, control);
      drawn.push(control.element);
    }
    arrange(partsList, drawn);
    // Once in the page, so motion can tell whether the mark sits in a panel still entering.
    for (const marked of rising) surface.motion.rise(marked);
    rising = [];
    shownMarks = new Set(markKeys(body.parts.flatMap((part) => part.lines)));
  };
  draw(view);
  return {
    element,
    firstControl: () =>
      partsList.querySelector<HTMLElement>(":scope > .part > .lines > .line") ?? element,
    panels: () => [...partsList.querySelectorAll<HTMLElement>(":scope > .part")],
    update: draw,
  };
}
