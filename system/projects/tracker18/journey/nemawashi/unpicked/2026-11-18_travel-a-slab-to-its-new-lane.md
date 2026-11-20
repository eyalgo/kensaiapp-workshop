# 根回し Nemawashi seed — let a slab be moved, and travel to its new lane

## What it is

The carried tracker moves a task through its workflow with tracker17's plain buttons, and the confirmation
strip for cancelling (`web/pages.py`, `confirm_strip`). It has no slab, no travel and no burst:
`grep -rn "view-transition" products/tracker18/web` finds nothing. After this seed, every slab and the task
page offer exactly the moves tracker17's rules allow, and a press sends the slab flying to its new lane
(Chrome, Safari: a cross-document view transition; Firefox: a short fade), the two lanes' counts roll,
a move to `done` bursts and says "Done.", a second press mid-flight is saved, and a move the workflow does
not allow is refused with its reason. It completes Key Use Case 3, the move the design is named for.

Serves the Way `design-to-the-edge`: this is the signature motion. Moves the finish line's first bar, Works
(Key Use Case 3), and its fourth bar, Shows the design.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `slab-travel` (*Delivers*; *Behaviour*: "the slab flies
from its old lane to its new one"; *Command*: "presses a second move on the same slab, and finds the second
move saved"; *Artifact*: the `@view-transition` rule, `motion.js`), § 4 MO-2 to MO-5, EX-15, § 11 R-1, and
`products/tracker18/docs/adr/0004-draw-the-travel-as-a-cross-document-view-transition.md`. SRS FR-18, FR-19,
NFR-3, AC-28, AC-29. NFDR QC-83, QC-84. `products/tracker18/docs/DESIGN.md` § Motion, § Components.

Divergence from the slice: its *Artifact* line says `domain/workflow.py` exists. It does already, carried from
tracker17 (`ls products/tracker18/domain/workflow.py`), so that part is met and this seed does not write it.

Divergence from the proposal (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-19_pin-selenium-and-fetch-drivers`, 2026-11-20): Edge leaves the list of browsers that draw the travel, and `second-press` runs its QC-84 test in every supported browser rather than four, because the SRS at version 4 and ADR-0008 drop Edge (SRS NFR-13; SDD v4 § 4, which names Chrome and Safari as the browsers that draw cross-document view transitions).

## Stations — dynamic checklist

- [ ] move-buttons-on-the-slab — slab and task page offer the allowed moves as buttons at rest, none on `done` or `cancelled`, never "Reopen"; a cancel shows the in-place confirmation; a refused move shows its reason beside the status word
- [ ] travel-and-counts — `@view-transition`, the travel's and the counts' names and keyframes, `pointer-events: none` on the overlay; `motion.js` sets the departing mark at the form's submission; status word and confirmation line on the landing page's first frame; the landing slab marked; Firefox fade and reduced-motion fade
- [ ] second-press — a press on a travelling slab acts on the saved status and the slab travels on from its landing place; the one test that relies on the script parsing (QC-84) runs in every supported browser
- [ ] burst-and-done — the burst on one canvas, the pop, the border turning go, "Done." in the display face; a task moved to `done` or `cancelled` loses "Overdue" and its alarm border; `python3 tests/timed_run.py` exits 0 and covers a move

## Relation to existing work

Needs the slabs and `motion.js` of `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`,
and the four-browser suite of `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`.
It is the slice that tests whether input reaches the live page through a view transition, which the SDD's
§ 7 names as what `slab-travel` validates in `first-board`. `tracker18 · nemawashi ·
2026-11-18_steady-the-timed-run-tests`, retired 2026-11-19, reshaped the harness's entry that the "covers
a move" bar calls: `main` now takes each measurement as a handed-in input that defaults to the real one,
so `python3 tests/timed_run.py` runs as written.

## Out (later / elsewhere)

A moved slab leaving a board narrowed by status — slice `narrow-and-sort`. The turning arc on an
`in-progress` mark — `tracker18 · nemawashi · 2026-11-18_add-long-motion-and-the-pause-control`. Confirmations
for deleting a task or a project — slice `delete-and-rename`.
