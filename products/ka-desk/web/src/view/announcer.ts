/** A live region that speaks a short message to assistive technology without moving focus. */
export type Announcer = {
  /** Put this in the document once; it is the live region itself. */
  element: HTMLElement;
  /** Replaces the region's text, so the same message said twice is heard twice. */
  announce: (message: string) => void;
};

export function createAnnouncer(doc: Document): Announcer {
  const element = doc.createElement("div");
  element.setAttribute("role", "status");
  element.setAttribute("aria-live", "polite");
  element.className = "announcer";
  return {
    element,
    announce(message) {
      element.textContent = "";
      element.textContent = message;
    },
  };
}
