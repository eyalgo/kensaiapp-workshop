/**
 * The web font service's stylesheet, added from script once the first view is drawn. It is not in
 * `index.html`: the page's policy allows no inline handler, and a stylesheet the page waits on would
 * hold the first draw back. Added here it blocks nothing, and a failed load changes nothing — every
 * font stack in `style.css` already ends in a typeface on the computer (CP-35, CP-36).
 */

/** The one address ka-desk asks the font service for: Space Grotesk 500 and 700, Inter 400, 500 and 600. */
const STYLESHEET_ADDRESS =
  "https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@500;700&family=Inter:wght@400;500;600&display=swap";

/** Marks the link this module added, so a second call finds it and adds nothing. */
const MARK = "data-ka-desk-fonts";

/** Adds the font stylesheet's link to the document's head, once however many times it is called. */
export function addFontStylesheet(doc: Document): void {
  if (doc.head.querySelector(`link[${MARK}]`) !== null) return;
  const link = doc.createElement("link");
  link.rel = "stylesheet";
  link.href = STYLESHEET_ADDRESS;
  link.setAttribute(MARK, "");
  doc.head.append(link);
}
