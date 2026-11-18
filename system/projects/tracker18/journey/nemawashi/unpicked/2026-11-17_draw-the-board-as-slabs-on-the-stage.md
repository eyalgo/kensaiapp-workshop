# 根回し Nemawashi seed — draw the board as slabs in lanes on the tilted stage

## What it is

The carried tracker shows a task list in tracker17's plain layout. After this seed, a project's Tasks view
is a board: four lanes in workflow order, each headed by its word and count, tasks as slabs thick by
priority, "Overdue" with a solid `alarm` border, on a tilted stage that the pointer turns and tips, entered
from depth, with the entrance ending at the first input, focus that raises a slab, lanes that stack
below 1040px, and an empty-lane sentence. It is the 3D board the design exists to show, and the one place
the SDD fears a miss on speed: a board of 1,000 tasks with 20 comments each must load within one second in every
browser (SRS NFR-1, § 11 R-3).

Serves the Way `design-to-the-edge`. Moves the finish line's fourth bar, Shows the design (the stage, the
slabs, the depth), and the first bar's Key Use Case 3 up to the move, which is the slab-travel slice.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `first-board` (*Behaviour*: the lanes, slabs, Tab
order, pointer, entrance, 1040px and 400% zoom, reduced motion; *Command*: the 1,000-task test and the
entrance test; *Artifact*: `motion.js`), § 4 MO-3, SF-3, TS-7, § 11 R-3, `products/tracker18/docs/DESIGN.md`
§ Layout, § Elevation & Depth, § Components, and ADR-0003 in `products/tracker18/docs/adr/`. NFDR QC-48,
QC-77, QC-80, QC-83. The markup to restyle: tracker18's own `products/tracker18/web/pages.py`, carried from
tracker17's by `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`
(ADR-0007: nothing is imported from tracker17).

## Stations — dynamic checklist

- [ ] board-markup — lanes and slabs from the tracker's own tasks, in the board's sort, each slab carrying its fields at rest
- [ ] stage-and-slabs-style — the stage, depth and thickness by priority, focus rising flat to the reader, narrow layout and 400% zoom
- [ ] motion-script — `motion.js`: pointer turn and tip within DESIGN's angles, the entrance and its skip at the first input, reduced motion off every pointer-driven effect
- [ ] speed-bar — `python3 tests/timed_run.py` exits 0; the 1,000-task e2e test in each browser finds load within one second
- [ ] screens-checked — § 4 TS-7's four checks on the Tasks view; the slab offers no move button yet

## Relation to existing work

Needs `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page` for tokens, fonts and the
stylesheet, and `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` for the
browser tests. Retiring it meets the slice `first-board`'s bar; the slices after it all rest on that slice.

## Out (later / elsewhere)

Moving a task, the travel, the burst and the status-mark redraw — slice `slab-travel`. The swaying floor,
drifting lights, breathing border and every other long motion, and the pause control — slice
`long-motion-and-pause`. Filter and sort controls and All tasks — slice `narrow-and-sort`. The theme
control — slice `two-themes`. Comments, deletion and the summary — their slices.
