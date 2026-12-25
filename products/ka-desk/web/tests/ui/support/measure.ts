/** The elements of a drawn page that a person could see or reach, announcer and hidden parts left out. */
export function shownElements(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>("*")].filter(
    (element) => !element.closest("[hidden], .announcer"),
  );
}

type Colour = { r: number; g: number; b: number; a: number };

/** Reads a computed `rgb(...)` or `rgba(...)` colour; anything else is a defect the test should show. */
export function readColour(value: string): Colour {
  const match = /^rgba?\(([^)]+)\)$/.exec(value.trim());
  const parts = match?.[1]
    ?.split(/[ ,/]+/)
    .filter(Boolean)
    .map(Number);
  if (parts === undefined || parts.length < 3) throw new Error(`not an rgb colour: ${value}`);
  return { r: parts[0] ?? 0, g: parts[1] ?? 0, b: parts[2] ?? 0, a: parts[3] ?? 1 };
}

function luminance({ r, g, b }: Colour): number {
  const linear = [r, g, b].map((channel) => {
    const unit = channel / 255;
    return unit <= 0.03928 ? unit / 12.92 : ((unit + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * (linear[0] ?? 0) + 0.7152 * (linear[1] ?? 0) + 0.0722 * (linear[2] ?? 0);
}

/** The WCAG contrast ratio of two opaque colours. */
export function contrast(a: Colour, b: Colour): number {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return ((light ?? 0) + 0.05) / ((dark ?? 0) + 0.05);
}

/** The ground an element sits on: the nearest ancestor with a painted background. */
export function groundOf(element: Element): Colour {
  for (let node = element.parentElement; node !== null; node = node.parentElement) {
    const colour = readColour(getComputedStyle(node).backgroundColor);
    if (colour.a > 0) return colour;
  }
  return { r: 255, g: 255, b: 255, a: 1 };
}

/** The ground a text stands on: the element's own painted background first, then its ancestors'. */
export function textGroundOf(element: Element): Colour {
  const own = readColour(getComputedStyle(element).backgroundColor);
  return own.a > 0 ? own : groundOf(element);
}

/** The text an element draws itself, not what its children draw. */
export function ownText(element: Element): string {
  return [...element.childNodes]
    .filter((node) => node.nodeType === Node.TEXT_NODE)
    .map((node) => node.textContent ?? "")
    .join("")
    .trim();
}
