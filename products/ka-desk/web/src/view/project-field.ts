import type { ProjectField, Row } from "../bridge";
import { arrange, createStatusMessage, makeElement } from "./element";
import { reportFailure, type Surface } from "./shared-controls";

/** One row's "Project name" field and the lines under it. */
export type FieldControl = {
  element: HTMLElement;
  input: HTMLInputElement;
  /** Takes a newer view of the row: its words change, what the owner typed never does. */
  update: (row: Row) => void;
};

/** The elements of one field, made once and kept for as long as its row lives. */
type Parts = {
  element: HTMLElement;
  openNow: HTMLElement;
  labelText: HTMLElement;
  input: HTMLInputElement;
  open: HTMLButtonElement;
  withdrawnHolder: HTMLElement;
  status: HTMLElement;
};

/** The control is offered when the core offers it and the text holds a character other than a space. */
function holdsAName(text: string): boolean {
  return /[^ ]/.test(text);
}

/**
 * The elements in their order: the open-now line (put in when the row has one), the label with
 * its text and the control, the withdrawn line as plain text, and the live region that holds the
 * being-read, refusal and unusable lines, which are announced.
 */
function buildParts(doc: Document): Parts {
  const element = makeElement(doc, "div", "project-field");
  const openNow = makeElement(doc, "p", "open-now");
  openNow.tabIndex = -1;
  const entry = makeElement(doc, "div", "field-entry");
  const label = makeElement(doc, "label", "field-label");
  const labelText = makeElement(doc, "span", "field-label-text");
  const input = makeElement(doc, "input", "field-input");
  input.type = "text";
  input.autocomplete = "off";
  input.spellcheck = false;
  input.setAttribute("autocapitalize", "off");
  label.append(labelText, input);
  const open = makeElement(doc, "button", "field-open");
  open.type = "button";
  entry.append(label, open);
  const withdrawnHolder = makeElement(doc, "div", "field-withdrawn-holder");
  const status = makeElement(doc, "div", "field-status");
  status.setAttribute("role", "status");
  element.append(entry, withdrawnHolder, status);
  return { element, openNow, labelText, input, open, withdrawnHolder, status };
}

/** The words of the label and the control, and the screen-reader names the core gives them. */
function showWords(parts: Parts, field: ProjectField): void {
  parts.labelText.textContent = field.label;
  parts.open.textContent = field.open;
  for (const [element, name] of [
    [parts.input, field.label_name],
    [parts.open, field.open_name],
  ] as const) {
    if (name === undefined) element.removeAttribute("aria-label");
    else element.setAttribute("aria-label", name);
  }
}

/** The lines under the field: each keeps its node while its words stay, so each is said once. */
function createLines(doc: Document, parts: Parts): (field: ProjectField) => void {
  const withdrawn = createStatusMessage(doc, "field-withdrawn");
  const reading = createStatusMessage(doc, "field-reading");
  const refusal = createStatusMessage(doc, "field-refusal");
  const unusable = createStatusMessage(doc, "field-unusable");
  return (field) => {
    withdrawn(parts.withdrawnHolder, field.withdrawn);
    reading(parts.status, field.reading);
    refusal(parts.status, field.refusal);
    unusable(parts.status, field.unusable);
    const inOrder = [".field-reading", ".field-refusal", ".field-unusable"].flatMap((selector) => {
      const found = parts.status.querySelector<HTMLElement>(`:scope > ${selector}`);
      return found === null ? [] : [found];
    });
    arrange(parts.status, inOrder);
  };
}

/**
 * Draws the open-now line, the labelled text field with its control, the withdrawn line, and the
 * being-read, refusal and unusable lines in a live region. The page keeps what the owner types and
 * never fills the field from a view; it decides only whether the control is there to use.
 */
export function createProjectField(surface: Surface, instance: string): FieldControl {
  const parts = buildParts(surface.announcer.element.ownerDocument);
  const { element, input, open } = parts;
  const showLines = createLines(surface.announcer.element.ownerDocument, parts);
  let offered = false;
  let drawn = false;
  let answered = "";

  const canOpen = (): boolean => offered && holdsAName(input.value);
  // A control that is withdrawn while it holds focus hands focus to the field it opens, so focus
  // never falls back to the page.
  const showControl = (): void => {
    const hadFocus = open.ownerDocument.activeElement === open;
    open.hidden = !canOpen();
    if (open.hidden && hadFocus) input.focus();
  };
  const openIt = (): void => {
    if (!canOpen()) return;
    surface.bridge.openProject(instance, input.value).catch((error: unknown) => {
      reportFailure("opening a project failed", error);
    });
  };
  input.addEventListener("input", showControl);
  input.addEventListener("keydown", (event) => {
    if (event.key !== "Enter" || event.isComposing) return;
    event.preventDefault();
    openIt();
  });
  open.addEventListener("click", openIt);

  const update = (row: Row): void => {
    const field = row.field;
    if (field === undefined) return;
    showWords(parts, field);
    offered = field.offered;
    showControl();
    if (row.open_now === undefined) parts.openNow.remove();
    else {
      parts.openNow.textContent = row.open_now.text;
      if (parts.openNow.parentElement === null) element.prepend(parts.openNow);
    }
    showLines(field);
    // A refusal or an unusable line that is new takes focus into this row's field, but not on the
    // first draw, when the list opening already decides where focus goes.
    const said = `${field.refusal ?? ""}\n${field.unusable ?? ""}`;
    const fresh = said !== answered && said !== "\n";
    answered = said;
    if (fresh && drawn) input.focus();
    drawn = true;
  };
  return { element, input, update };
}
