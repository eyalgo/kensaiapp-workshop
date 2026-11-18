# 根回し Nemawashi seed — let the operator pick Night or Day, and keep the pick

## What it is

The carried tracker has one look, and `grep -rn "data-theme" products/tracker18/web` finds nothing. After
the first-board seeds the theme follows the machine's setting and has no control. After this seed, a theme
control sits with the header on every page but the unreadable-data page: two segments, Night and Day, and a
caption. A press cross-fades the page into that theme (Firefox changes with no cross-fade). The pick holds
over a later change of the machine's setting, on every page, after a reload and after a restart, and no
frame shows another theme first. Day takes every colour, glow and control state from its own values, and
the unreadable-data page keeps following the machine.

Serves the Way `design-to-the-edge`. Moves the finish line's fourth bar, Shows the design (every limit checked
in both themes), and its first bar's AC-31.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `two-themes` (*Delivers*; *Behaviour*: "The control offers
no way back to following the machine"; *Command*: "AC-31 in full, with the first frame's theme read before
any script runs"; *Artifact*: `domain/display.py`, the no-pick rule), § 4 DC-1 to DC-4, MO-4, EX-10, EX-20,
and `products/tracker18/docs/adr/0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md`.
FDR § Two themes, § The display choices, R-137. SRS FR-44, FR-57 to FR-59, DR-7, DR-8, AC-7, AC-31, AC-35.
NFDR QC-68, QC-85. `products/tracker18/docs/DESIGN.md` § Colors. A recommendation of the PM's `shukuba-refine`
of `tracker18 · tobiishi · 2026-11-18_write-setup-instructions` asked for this seed to carry its README lines.

## Stations — dynamic checklist

- [ ] saved-theme-pick — `domain/display.py` holds the theme pick and its refusal; the pick reaches the root element as `data-theme` before the first frame; a broken pick shows the unreadable-data page in the machine's theme (AC-7, DR-8)
- [ ] day-theme-and-control — every token the design system defines given a Day value, the four failing colour pairs used nowhere, native controls drawn in the shown theme; the two-segment control and its caption, the cross-fade keyed on the departing mark, Firefox without it
- [ ] checks-and-readme — AC-31, AC-35, § 4 TS-7's checks on every screen in both themes; the README says the saved data also keeps the theme and setting it aside resets it (FR-44); `tests/integration/test_start.py`'s README test drops "theme" from `NOT_YET_HELD_SUBJECTS`

## Relation to existing work

Needs the stylesheet and tokens of `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`,
the browser suite of `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, and the
departing mark `tracker18 · nemawashi · 2026-11-18_travel-a-slab-to-its-new-lane` first sets (MO-4's theme
clause shares it: if this seed lands first it sets the mark for the theme form alone). `tracker18 · nemawashi
· 2026-11-18_add-long-motion-and-the-pause-control` also needs `domain/display.py`; whichever lands first
makes it.

## Out (later / elsewhere)

The pause control and the saved motion setting — `tracker18 · nemawashi ·
2026-11-18_add-long-motion-and-the-pause-control`. A way back to following the machine, which the control
does not offer. Screens that do not exist yet: each later slice checks its own in both themes.
