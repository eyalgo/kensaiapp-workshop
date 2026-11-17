# ADR-0003: Run one script in every page, bounded to eight jobs, with every page whole without it

**Status:** Accepted
**Date:** 2026-11-17

## Context

tracker17 ran no script in any page (tracker17's ADR-0003). tracker18's UXD and design language ask
for things CSS cannot draw: a stage and a slab that turn toward the pointer, and a sheen that follows
it (UXD UX-I10; DESIGN § Elevation & Depth); an entrance that ends at the operator's first input (UXD
UX-I11; `system/experience/visual_restrictions.md`, `effects-never-block`); and the burst drawn on
one canvas (DESIGN § Motion). CSS reacts to hover and focus and nothing else: it cannot read the
pointer's position, detect the first input or draw particles (SDD § 2, row 2).

The travel also needs the page being left to name the slab that departs. Version 1 of the SDD read it
from the pressed button's focus. Safari does not focus a button on a click, so a pointer press in
Safari named nothing and drew no travel (SDD RN-18, citing MDN's `<button>` page, § Clicking and
focus, read 2026-11-17).

## Decision

Every page loads one script, `web/surface/motion.js`, from the tracker's own address, with `defer`.
No script is inline. It does eight things and no ninth (SDD § 4 MO-3):

1. turns the floor toward the pointer and tips a slab, within the angles DESIGN sets;
2. positions a slab's and a button's sheen at the pointer;
3. leans a button toward the pointer;
4. draws a ripple from a press;
5. draws the burst on one canvas after a saved move to `done`;
6. ends a page's entrance at the first input, by setting one attribute on the root;
7. skips a running view transition at the first input, so the live page takes it (ADR-0004);
8. marks the slab whose move form, or the theme segment whose form, is being submitted, by setting
   one attribute on it at the form's `submit` event.

It reads the machine's reduced-motion setting and moves nothing while it is on. It reads
`data-motion` and leaves paused motion paused. It makes no request, stores nothing in the browser,
changes no text, moves no focus, and changes nothing a page says about the operator's work. With the
script absent the page is whole and every function works: the stage rests at `tilt-rest`, the
entrance plays to its capped end, a move to `done` shows "Done." with no burst, and a moved slab
appears in its new lane in ADR-0004's fallback form (SDD § 4 MO-3, EX-2). The product promises
nothing more than that in a browser with scripts turned off (SDD § 11 R-8).

The page policy allows that one file and nothing inline (SDD § 4 SEC-3).

The script is checked in the browsers that run it, at the end-to-end layer, and by walks over its
text at layer 6. No JavaScript runtime is installed for it: it has no Node parse gate and no
`node:test` suite. **This half is reconstructed, and confirmed** — see *Traces to*.

## Alternatives ruled out

- **No script in any page**, tracker17's shape exactly. It would win if the CDO dropped the pointer
  tilt, the sheen, the magnet, the skip and the burst, and Safari focused a button on a click. It
  lost because the UXD and the design language require all five, and CSS cannot draw them or name
  the pressed slab in Safari (SDD § 2, row 2; RN-3).
- **Name the departing slab from the pressed button's focus.** It needs no eighth job. It lost
  because Safari does not focus a button on a click, so no pair formed and no travel was drawn in
  one of the three browsers that draw view transitions (SDD RN-18).
- **Name it with CSS alone**, through `:active` on the button. It lost because `:active` does not
  hold through the navigation (SDD RN-18).
- **Name it with a mark `web` writes.** It lost because the page being left was built before the
  press (SDD RN-18).
- **Give the script a Node toolchain**, so the JavaScript packet's two gates, `node --check` and
  `node --test`, run over it (`<CORE>/doctrine/engineering/languages/javascript/quality_gates.md`
  § The two gates). It lost, in this record's reading, because the packet's own runtime is Node with
  "no browser runtime in scope" (`toolchain.md` § Runtime), so a Node test cannot reach what the
  script does in a page. It would add Node to the suite's prerequisites, which SDD § 4 RT-4 does
  not list. For `node --test` that settles it. For `node --check` it holds through one path only:
  a script that does not parse never runs, and by this record's design every page is whole without
  it, so most end-to-end tests still pass. The parse error is caught by a test that relies on one of
  the script's jobs in every browser, and the one that does so in all four, Firefox included, is
  QC-84's test that a pointer press leaves the pressed slab the only element carrying the departing
  mark (the eighth job).

## Consequences

Easier: the five motions and the departing mark the surface requires are drawn, and the pages stay
whole without them, so UXD UX-I8 and UX-I9 hold by construction as they did in tracker17.

Harder: the reader reads a second language, and a page can now change after it loads in the ways
the eight jobs name. The policy that refused every script now allows one file (SDD § 9 TO-1). The
script's rules — no request, no storage, no text, no focus — are held by walks over its source and
by the end-to-end layer, not by a JavaScript gate. A syntax error is caught only by a browser, and
only through QC-84's departing-mark test: a change that drops or narrows that test removes the one
check that fails when the script does not parse. The failure it reports is a missing mark, not a
syntax error with a line number.

Undoing it costs deleting `motion.js`, one line in the page policy, the three pointer-driven
motions, the skip and the burst. The travel and the theme cross-fade then take their fallback form
in every browser. No rule, page or test above the surface changes (SDD § 9 TO-1).

**Dependence:** Safari's choice not to focus a button on a click, which is why the eighth job exists
(MDN's `<button>` page, § Clicking and focus, read 2026-11-17). Should Safari start focusing it, the
eighth job still works and is no longer the only way, and nothing here moves. The `submit` event
firing for a pointer press and a keyboard press alike is the HTML standard's and is held by every
browser the product supports.

## Traces to

- `products/tracker18/docs/SDD.md` § 2, the shape table's rows 1 and 2, and *What undoing it would
  take*; § 4 MO-3, MO-4, SEC-3, EX-2; § 9 TO-1; § 11 R-8.
- `products/tracker18/docs/SDD.md` SDD Review Notes RN-3, RN-17, RN-18.
- `products/tracker17/docs/adr/0003-no-script-in-any-page.md` — the record this one stands in place
  of for tracker18 (ADR-0001).
- **Reconstructed, then confirmed:** that the script is held to no Node gate. The SDD names three
  test layers run by pytest (§ 4 TS-1) and pins only pytest, ruff, mypy and `selenium` (§ 4 RT-4).
  It never names Node, and never argues against the JavaScript packet's gates. The project card is
  to read `Languages: Python, JavaScript` (SDD § 3, the units; RN-6), which puts the packet in force.
  Confirmed with one addition, that QC-84's departing-mark test is the parse catch, folded in above
  (`products/tracker18/docs/trail/architecture/cycle-1.md` § 2.2; the reasoning in
  `products/tracker18/docs/trail/architecture/self_answer-1.md` § 2.2). Confirming reads the SDD as
  it stands and changes nothing in it.

## Binds

QC-27, QC-34, QC-69, QC-73, QC-77, QC-84.
