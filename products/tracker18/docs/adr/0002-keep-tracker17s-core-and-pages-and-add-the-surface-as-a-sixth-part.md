# ADR-0002: Keep tracker17's rule core and whole pages, and add the surface as a sixth part that nothing imports

**Status:** Accepted
**Date:** 2026-11-17

## Context

tracker18's rules are tracker17's, pinned and finished (SRS C-5), so inside the finish line's horizon
every change arrives in the surface: the pages, the styles, the motion and the two new saved fields
(SDD § 2, force 1). The PRD names the surface as where behaviour could drift from tracker17's (PRD
§ Risks). The one outside edge that moved is the browser: four of them now, and what each can draw
differs (SRS NFR-16; SDD § 2, force 2). The UXD keeps whole pages that do not update themselves (UXD
UX-I8, UX-I9). A reader must be able to set tracker18 beside tracker17 and see that only the surface
changed (PRD § Why This).

tracker17's ADR-0001 put the rules in a core with no input or output, behind server-rendered pages,
in five parts, and says a sixth part needs a new record. This is that record, for tracker18.

## Decision

tracker18 keeps tracker17's five parts, seven seams and direction of dependence whole, and adds one
part, the **surface**, as the directory `web/surface/`. It holds the design system's `tokens.css`,
copied as it stands; the product's one stylesheet, `tracker18.css`, holding every component's style,
every long motion, every move, the view transitions, both themes and their stilled and reduced
forms; the one script, `motion.js` (ADR-0003); and `fonts/`, the three type families as shipped. It
owns the markup vocabulary `web` writes to: the attribute names, class names and transition names.
The eighth seam, `SM-8`, is that vocabulary, and nothing crosses it outward.

The surface is imported by nothing and imports nothing. `web` serves its files as bytes at
`/surface/<path>`, and the browser reads them. `web` writes markup and nothing that draws: no style,
no animation and no script of its own. The surface holds no rule, no wording, no fetch and no
storage, and every value it draws is the design language's, through `tokens.css`. It sits under
`web/` because it is an adapter's asset and touches nothing but the browser.

The two display choices join the rule core as one new module, `domain/display.py`, and the
operator's actions gain two (ADR-0006). The physical module set is SDD § 3's: `domain/`,
`application/`, `persistence/`, `web/`, `web/surface/`, `main.py`, `errors.py` and `tests/`, in two
units. The product root is one Python package. `web/surface` is a directory that nothing builds,
whose one script is JavaScript.

## Alternatives ruled out

- **A browser application over a local data interface**, the page fetching data and drawing the
  board itself. It would win if pages had to change without a reload. It lost because pages appear
  whole and do not update themselves (UXD UX-I8, UX-I9), the product exposes no programmatic
  interface (SRS § 5.2), and it rebuilds what is finished, adding a second state, an interface
  between the two, and a body of code the reader has to read (SRS NFR-10) (SDD § 2, row 3).
- **Partial-page updates**, a fragment fetched and swapped in after each action. It would win if
  some actions should not reload the page. It lost because a page appears whole or not at all, back,
  forward and reload must work on every page (UXD UX-I8, UX-I9, § 4), and it adds the interface the
  browser application adds (SDD § 2, row 5).
- **Styles and motion written by `web` into each page**, so the parts stay five. It is one part
  fewer to read. It lost because it puts drawing into the part that builds pages, where every change
  to the look reaches the code that reads requests, and the surface could no longer be replaced
  without touching `web`'s routes (FDR PD-17; SDD § 3, the `web` row's *Must not own*).

## Consequences

Easier: the surface can change without touching a rule, and the rule core and its tests carry from
tracker17 as they stand (ADR-0007). Removing the surface is one directory and the page builders in
`web` (SDD § 2, *What undoing it would take*). The four-browser difference is held in one part,
where every move has a form a browser that cannot draw it takes (ADR-0004).

Harder: a sixth part and an eighth seam are more for the reader to read, and the PRD names the
surface's code as the first thing that could fail the Simple-to-read bar (PRD § Risks). The surface
holds a language the Python checks do not read, so its rules are checked by walks over its text
files rather than by an import graph.

Every later change is checked against the import graph and the layer clauses this record binds. A
change that gives the surface Python, a rule, a word or a fetch, or gives `web` a style or a script
of its own, needs a new record that stands in place of this one.

**Dependence:** none outside the product beyond tracker17's ADR-0001's. The browsers' drawing is
ADR-0004's dependence, not this record's.

## Traces to

- `products/tracker18/docs/SDD.md` § 2 — the seven forces, the shape table (row 1 taken; rows 3 and
  5 not taken), *Where this product falls* and *What undoing it would take*.
- `products/tracker18/docs/SDD.md` § 3 — the parts table, the units table, the seams `SM-1` to
  `SM-8`, and the direction of dependence.
- `products/tracker18/docs/SDD.md` SDD Review Notes RN-1, RN-6.
- `products/tracker18/docs/fdr.md` PD-17.
- `products/tracker17/docs/adr/0001-rule-core-behind-server-rendered-pages.md` — the record this one
  extends for tracker18 (ADR-0001 here says how).
- The third alternative is read off SDD § 3's `web` and `surface` rows, which give each part what
  the other must not own; the SDD argues it in no shape-table row, so that half is **reconstructed**.

## Binds

QC-1, QC-23, QC-27, QC-65, QC-67, QC-71, QC-73.
