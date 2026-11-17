# 根回し Nemawashi seed — put the design system on every page, offline, in the shipped fonts

## What it is

The carried tracker has tracker17's plain `web/style.css` and no surface: `products/tracker18/web/surface/`
holds only `.gitkeep` (checked 2026-11-17: `ls products/tracker18/web/surface`). After this seed, every
page — Projects, Tasks, task, People, not-found, the unreadable-data page — is drawn from the design
system's `tokens.css` and the product's one stylesheet, in the three shipped type families served by
the tracker, with nothing loaded from outside the machine, still ambient lights where DESIGN puts them, the
theme following the machine's setting, reduced motion honoured, and every page whole without its script.
The look changes; the page structure and the rules do not. The board's slabs and stage are the next seed.

Serves the Way `design-to-the-edge`. Moves the finish line's fourth bar, Shows the design, its first step
(tokens, fonts, the limits in `system/experience/` on every screen), and its first bar's network-off checks.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `first-board` ("Every page's text is drawn in the three
shipped families"; "the theme follows the machine's light or dark setting"; *Artifact*: `tokens.css`,
`tracker18.css`, `fonts/` with licences), § 3 (`surface`, `SM-8`), § 4 TS-3, TS-7, MO-1 (the reduced-motion
form only), DC-1 (the no-pick rule), `products/tracker18/docs/DESIGN.md`, and ADR-0002, ADR-0003, ADR-0006 in
`products/tracker18/docs/adr/`. NFDR QC-65 to QC-71, QC-73, QC-75, QC-77, QC-78, QC-79. Design source:
`system/projects/tracker18/material/tracker18-design-system/`.

## Stations — dynamic checklist

- [ ] surface-files — `tokens.css` copied from the design system, `fonts/` with each family's notice and `OFL.txt`, `tracker18.css` with its opening comment, `/surface/` served and confined (QC-65, QC-66, QC-75, QC-78)
- [ ] pages-in-the-system — every page's markup in the vocabulary `SM-8` names and styled from tokens only, no inline style; page whole without script (QC-67, QC-69)
- [ ] fonts-offline — network-off run finds every font face loaded, no fallback on text the tracker wrote (SRS AC-23)
- [ ] states-and-conditions — not-found and unreadable-data pages over still lights, no header links on the second; machine theme followed; reduced motion; § 4 TS-7's four checks on each page

## Relation to existing work

Needs `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address` for the pages and
`tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` for the browser checks its bar
names. `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage` builds on the stylesheet
and fonts it leaves.

## Out (later / elsewhere)

Slabs, lanes, the tilted stage, pointer motion, the entrance and the `motion.js` script —
`tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`. Every long motion and the pause
control — slice `long-motion-and-pause`. The theme control and Day as a pick — slice `two-themes`. The
travel and the burst — slice `slab-travel`.
