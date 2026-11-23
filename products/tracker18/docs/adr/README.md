# Architecture decision log — tracker18

> The decision log for tracker18. One file per architecturally significant decision, in this
> directory, numbered `NNNN-slug.md` and **append-only**: a reversal is a new record that supersedes
> an old one, never an edit to it.
>
> This index is a **projection** of those records and is rewritten as they land. Where a row here and
> the record it names disagree, **the record is right and the row is stale**.
>
> Written by the Principal Architect from the settled SRS and SDD. What each record contains is
> `<CORE>/templates/product-templates/adr_record_template.md`.
>
> **tracker17's accepted records bind tracker18 too**, as ADR-0001 says: seven whole, and three with
> a part a record here stands in place of. They live in `products/tracker17/docs/adr/` and are
> written "tracker17's ADR-n" in tracker18's documents. An `ADR-n` written alone is a row below.

| # | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](0001-carry-tracker17s-decisions-and-constraints-by-reference.md) | Carry tracker17's accepted decisions and its constraint set into tracker18 by reference, under pins | Accepted | 2026-11-17 |
| [ADR-0002](0002-keep-tracker17s-core-and-pages-and-add-the-surface-as-a-sixth-part.md) | Keep tracker17's rule core and whole pages, and add the surface as a sixth part that nothing imports | Accepted | 2026-11-17 |
| [ADR-0003](0003-run-one-bounded-script-in-every-page.md) | Run one script in every page, bounded to eight jobs, with every page whole without it | Accepted | 2026-11-17 |
| [ADR-0004](0004-draw-the-travel-as-a-cross-document-view-transition.md) | Draw the travel and the theme change as cross-document view transitions, with the reduced-motion form where a browser draws none | Accepted | 2026-11-17 |
| [ADR-0005](0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md) | Drive the four released browsers through WebDriver with Selenium, fetching their drivers once per machine and never during a run | Superseded by ADR-0008 | 2026-11-17 |
| [ADR-0006](0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md) | Keep the display choices as two fields of the one saved state, carried onto each page's root element, and let an unpicked theme follow the machine in CSS | Accepted | 2026-11-17 |
| [ADR-0007](0007-copy-tracker17s-code-and-import-nothing-from-it.md) | Copy tracker17's code into tracker18, and import nothing from tracker17's copy | Accepted | 2026-11-17 |
| [ADR-0008](0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md) | Drive Chrome and Firefox from images built on the machine, and Safari on the Mac, and drop Edge | Superseded by ADR-0009 | 2026-11-20 |
| [ADR-0009](0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md) | Drive Chrome and Firefox from images built on the machine through Selenium, and headless WebKit through Playwright in place of the released Safari | Accepted — supersedes ADR-0008 | 2026-11-23 |
