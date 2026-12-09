/** Makes an element with a class, and with its text when given; text goes in as text, never as markup. */
export function makeElement<Tag extends keyof HTMLElementTagNameMap>(
  doc: Document,
  tag: Tag,
  className: string,
  text?: string,
): HTMLElementTagNameMap[Tag] {
  const element = doc.createElement(tag);
  element.className = className;
  if (text !== undefined) element.textContent = text;
  return element;
}

/** A line of text a view may or may not carry: its class, and its words when it carries it. */
export type StatusLine = readonly [className: string, text: string | undefined];

/** Puts one paragraph per status line the view carries just before `anchor`, in the order given. */
export function drawStatusLines(
  parent: HTMLElement,
  anchor: Node | null,
  lines: readonly StatusLine[],
): void {
  for (const stale of parent.querySelectorAll(":scope > .status-line")) stale.remove();
  for (const [className, text] of lines) {
    if (text === undefined) continue;
    parent.insertBefore(
      makeElement(parent.ownerDocument, "p", `status-line ${className}`, text),
      anchor,
    );
  }
}

/** Puts each child at its place under `parent`, moving only a child that is out of place. */
export function arrange(parent: HTMLElement, children: readonly HTMLElement[]): void {
  children.forEach((child, index) => {
    const current = parent.children[index];
    if (current !== child) parent.insertBefore(child, current ?? null);
  });
}

/**
 * One message of a live region. It keeps its node while its words stay, so a message is said once
 * and a newer view that repeats it says nothing; call it with no text to take the message away.
 */
export function createStatusMessage(doc: Document, className: string) {
  let element: HTMLElement | null = null;
  return (region: HTMLElement, text: string | undefined): void => {
    if (text === undefined) {
      element?.remove();
      element = null;
      return;
    }
    element ??= makeElement(doc, "p", className);
    if (element.textContent !== text) element.textContent = text;
    if (element.parentElement === null) region.append(element);
  };
}
