# 根回し Nemawashi seed — set the surface moving, and add the control that pauses it

## What it is

Today nothing moves for longer than a press: `grep -rn "data-motion" products/tracker18/web` finds nothing,
and `products/tracker18/domain/display.py` does not exist. After this seed, the floor sways, the ambient
lights drift, an overdue slab's border breathes, a focused field's beam turns, and an `in-progress` arc turns
on the task page. One pause control sits with the header on every page but the unreadable-data page, says
"Motion playing", and stills all of it. The pick is saved in the tracker's data, so it holds across pages,
reloads and restarts, and a page opened while paused plays no long motion at any point.

Serves the Way `design-to-the-edge`. Moves the finish line's fourth bar, Shows the design (the
`motion-can-pause` and `reduced-motion-honoured` limits on every screen), and its first bar's AC-25 and AC-26.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `long-motion-and-pause` (*Delivers*; *Behaviour*: "A
press stills every long motion at once"; *Command*: "each long motion's element found with no running
animation five seconds after the page opened while paused"; *Artifact*: `domain/display.py`), § 4 MO-1, DC-1
to DC-4, EX-16, EX-17, EX-19, and `products/tracker18/docs/adr/0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md`.
FDR § Motion and the pause control, § The breathing border on overdue tasks, R-137. SRS FR-44, FR-48 to
FR-53, DR-7, DR-8, AC-7, AC-25, AC-26, AC-35. NFDR QC-83, QC-85. Design source:
`system/projects/tracker18/material/tracker18-design-system/`. A recommendation of the PM's `shukuba-refine` of
`tracker18 · tobiishi · 2026-11-18_write-setup-instructions` asked for this seed to carry its README lines.

Divergence from the proposal (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-19_pin-selenium-and-fetch-drivers`, 2026-11-20): `checks-and-readme` runs AC-25 and AC-26 in every supported browser rather than four, because the SRS at version 4 drops Edge (NFR-13, AC-2).

## Stations — dynamic checklist

- [ ] saved-motion-setting — `domain/display.py` with the motion setting and its refusal; the pause action through `application` into the saved file and onto the root element (`data-motion`); a broken motion setting shows the unreadable-data page (AC-7, DR-8)
- [ ] long-motions-and-stills — the five long motions of DESIGN § Motion's table on the elements the first-board seeds build, each stilled under both § 4 MO-1 selectors; the tower plate's turn is not here
- [ ] the-control — in the header on every page but UX-S9, last in the Tab order, three labels (playing, paused, reduced by the machine), the new name read without focus leaving it, a failed save leaves the label as it was
- [ ] checks-and-readme — AC-25 and AC-26 in every supported browser, AC-35 across two browsers, § 4 TS-7's checks with motion paused; the README says the saved data also keeps the pause setting and setting it aside resets it (FR-44); `tests/integration/test_start.py`'s README test drops "pause" from `NOT_YET_HELD_SUBJECTS`

## Relation to existing work

Needs the stage, slabs, fields and status mark of `tracker18 · nemawashi ·
2026-11-17_draw-the-board-as-slabs-on-the-stage`, and the browser suite of `tracker18 · nemawashi ·
2026-11-17_run-the-suite-in-four-browsers-offline`. `tracker18 · nemawashi · 2026-11-18_add-night-and-day-themes`
also needs `domain/display.py`; whichever seed lands first makes the file and the other adds its field. The
SDD's § 7 says `two-themes` does not depend on this slice. Its tower plate waits for slice `summary-towers`.

## Out (later / elsewhere)

The theme control and saved theme — `tracker18 · nemawashi · 2026-11-18_add-night-and-day-themes`. The tower
plate's turn — slice `summary-towers`. The comment form's beam on its own field — slice `comments-and-name`.
The travel and the burst, which still play while paused — `tracker18 · nemawashi ·
2026-11-18_travel-a-slab-to-its-new-lane`.
