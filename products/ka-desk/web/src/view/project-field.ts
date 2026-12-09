import type { Row } from "../bridge";
import { arrange, createStatusMessage, makeElement } from "./element";
import { reportFailure, type Surface } from "./shared-controls";

/** One row's "Project name" field and the lines under it. */
export type FieldControl = {
  element: HTMLElement;
  input: HTMLInputElement;
  /** Takes a newer view of the row: its words change, what the owner typed never does. */
  update: (row: Row) => void;
};

/** The control is offered when the core offers it and the text holds a character other than a space. */
function holdsAName(text: string): boolean {
  return /[^ ]/.test(text);
}

/**
 * Draws the open-now line, the labelled text field with its control, the withdrawn line, and the
 * being-read, refusal and unusable lines in a live region. The page keeps what the owner types and
 * never fills the field from a view; it decides only whether the control is there to use.
 */
export function createProjectField(surface: Surface, instance: string): FieldControl {
  const doc = surface.announcer.element.ownerDocument;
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
  const status = makeElement(doc, "div", "field-status");
  status.setAttribute("role", "status");
  const withdrawn = createStatusMessage(doc, "field-withdrawn");
  const reading = createStatusMessage(doc, "field-reading");
  const refusal = createStatusMessage(doc, "field-refusal");
  const unusable = createStatusMessage(doc, "field-unusable");
  let offered = false;
  let shownOpenNow = false;
  let answered = "";

  const canOpen = (): boolean => offered && holdsAName(input.value);
  const showControl = (): void => {
    open.hidden = !canOpen();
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

  // The withdrawn line is plain text; the other three are announced, so they live in the region.
  const withdrawnHolder = makeElement(doc, "div", "field-withdrawn-holder");
  element.append(entry, withdrawnHolder, status);

  const update = (row: Row): void => {
    const field = row.field;
    if (field === undefined) return;
    labelText.textContent = field.label;
    open.textContent = field.open;
    if (field.label_name !== undefined) input.setAttribute("aria-label", field.label_name);
    if (field.label_name === undefined) input.removeAttribute("aria-label");
    if (field.open_name === undefined) open.removeAttribute("aria-label");
    else open.setAttribute("aria-label", field.open_name);
    offered = field.offered;
    showControl();
    if (row.open_now === undefined) {
      openNow.remove();
      shownOpenNow = false;
    } else {
      openNow.textContent = row.open_now.text;
      if (!shownOpenNow) element.prepend(openNow);
      shownOpenNow = true;
    }
    withdrawn(withdrawnHolder, field.withdrawn);
    reading(status, field.reading);
    refusal(status, field.refusal);
    unusable(status, field.unusable);
    arrange(
      status,
      [".field-reading", ".field-refusal", ".field-unusable"].flatMap((selector) => {
        const found = status.querySelector<HTMLElement>(`:scope > ${selector}`);
        return found === null ? [] : [found];
      }),
    );
    const said = `${field.refusal ?? ""}\n${field.unusable ?? ""}`;
    const fresh = said !== answered && said !== "\n";
    answered = said;
    if (fresh && created) input.focus();
  };
  let created = false;
  return {
    element,
    input,
    update(row) {
      update(row);
      created = true;
    },
  };
}
