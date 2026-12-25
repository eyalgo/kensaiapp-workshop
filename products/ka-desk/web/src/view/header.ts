import type { Mark, View } from "../bridge";
import type { Motion } from "../motion/index";
import { type ChangeMark, createChangeMark } from "./change-mark";
import { makeElement } from "./element";
import { createPauseControl } from "./pause-control";

/**
 * The page's banner: the heading and the pause control always, and on the project view the open
 * project's controls between them.
 */
export type Header = {
  element: HTMLElement;
  /** Takes the words of a newer view; the buttons it drew stay in place. */
  update: (view: View) => void;
};

type ProjectControls = {
  element: HTMLElement;
  instance: HTMLButtonElement;
  project: HTMLButtonElement;
  state: HTMLElement;
  readonly mark: ChangeMark;
  old: HTMLElement | null;
};

function createControls(
  doc: Document,
  onOpen: (button: HTMLButtonElement) => void,
): ProjectControls {
  const element = makeElement(doc, "div", "header-project");
  const instance = makeElement(doc, "button", "header-instance");
  const project = makeElement(doc, "button", "header-project-name");
  instance.type = "button";
  project.type = "button";
  for (const button of [instance, project]) button.addEventListener("click", () => onOpen(button));
  const state = makeElement(doc, "span", "header-state");
  element.append(instance, project, state);
  const mark = createChangeMark(doc, "header-mark");
  return { element, instance, project, state, mark, old: null };
}

/**
 * Puts the state's mark right after the state words; true when the mark is newly shown. A view
 * that gives no mark only takes the element off the page, so the key the mark remembers outlives
 * it and the same mark, drawn again, does not rise.
 */
function drawStateMark(controls: ProjectControls, mark: Mark | undefined): boolean {
  if (mark === undefined) {
    controls.mark.element.remove();
    return false;
  }
  const isNewlyShown = controls.mark.update(mark);
  if (controls.mark.element.parentElement === null) controls.state.after(controls.mark.element);
  return isNewlyShown;
}

/**
 * Draws the banner. On the project view it names the instance and the project as two buttons,
 * followed by the state, its change mark and its old mark, in the words the view gives. A change
 * mark rises when it is newly shown, except as the project's controls are first drawn. Pressing
 * either button is `onOpen`'s to answer. On any other screen the banner is its heading and the
 * pause control, which is last on every screen.
 */
export function createHeader(
  doc: Document,
  motion: Motion,
  onOpen: (button: HTMLButtonElement) => void,
): Header {
  const element = makeElement(doc, "header", "banner");
  const heading = makeElement(doc, "h1", "header");
  const pause = createPauseControl(doc, motion);
  element.append(heading, pause.element);
  let controls: ProjectControls | null = null;

  return {
    element,
    update(view) {
      heading.textContent = view.header;
      pause.update(view.controls);
      if (view.body.screen !== "project_view") {
        controls?.element.remove();
        controls = null;
        return;
      }
      const body = view.body;
      const isFirstDrawing = controls === null;
      if (controls === null) {
        controls = createControls(doc, onOpen);
        element.insertBefore(controls.element, pause.element);
      }
      controls.instance.textContent = body.instance.name;
      controls.project.textContent = body.project;
      controls.state.textContent = body.state;
      controls.state.dataset.kind = body.state_kind;
      const isNewlyMarked = drawStateMark(controls, body.state_mark);
      if (body.old === undefined) {
        controls.old?.remove();
        controls.old = null;
      } else {
        controls.old ??= makeElement(doc, "span", "header-old");
        controls.old.textContent = body.old;
        if (controls.old.parentElement === null) controls.element.append(controls.old);
      }
      if (isNewlyMarked && !isFirstDrawing) motion.rise(controls.mark.element);
    },
  };
}
