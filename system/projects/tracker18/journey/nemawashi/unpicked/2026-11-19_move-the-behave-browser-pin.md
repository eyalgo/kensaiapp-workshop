# 根回し Nemawashi seed — move the `.behave/` browser pin inside the 30-day window, or have the owner record the exception

## What it is

The scenario folder's manifest pins `playwright==1.65.1` (`products/tracker18/.behave/pyproject.toml:8`).
The change `tracker18 · tobiishi · 2026-11-18_measurement-seams` found that this pin installs Chromium
158.0.8127.18, and that Chrome had shipped two Stable updates with Critical fixes since that build (2026-11-11
and 2026-11-17). It treated the build as affected. NFDR QC-40 gives a critical advisory 30 days, and the
oldest of these is dated 2026-11-11, so the pin has to move, or the owner has to record a dated exception,
by **2026-12-11**; the 2026-11-17 fixes are owed by 2026-12-17. Today is 2026-11-19. The chain's QA step
writes Behave scenarios and the close runs them before every seal, so every later change runs on this build.

After this seed, either the pin names a Playwright whose Chromium has those fixes, with `.behave/uv.lock`
relocked and the scenarios still passing, or the owner has recorded a dated exception. The exception is the
owner's call and this seed does not take it.

Serves the Way `show-it-real`: the window is a rule this instance states in public, and its history should
show it kept, or why it was not. It is a quality seed, so the pick ranks it ahead of feature seeds where
nothing else decides. Moves the finish line's first bar, Works: the scenarios the close runs are part of "the
full automated suite passes", and they run on this browser.

## Source

Cut from `products/tracker18/docs/nfdr.md` § 2 QC-40 ("with the browser build that `.behave/`'s
browser-driving library installs where that folder is present", "its dated-exception path"; lines 304-330 at
version 9), found by the four-document pass and by the recommendation of the PM's `shukuba-refine` of
`tracker18 · tobiishi · 2026-11-18_measurement-seams` (carried through the retired seed's answer: the refine's
Next moves row 1, `system/projects/tracker18/docs/nemawashi-refine/2026-11-18_steady-the-timed-run-tests_report.md`
§ *The docs cut*). Dates and the build number: `change_design.md` lines 285-296 of that change, read 2026-11-19;
this cut re-read the pin, not the build or the vendor's feed. No live seed or station names it
(`grep -rli "playwright" system/projects/tracker18/journey/nemawashi/unpicked system/projects/tracker18/journey/shukuba` finds only this seed).

## Stations — dynamic checklist

- [ ] measure-now — what Chromium the pin installs today, which Playwright releases ship a newer one, and what the vendor feed says of the build; settles whether moving is possible and whether the owner's exception is wanted instead
- [ ] move-the-pin — `playwright` in `.behave/pyproject.toml` set to the chosen `==` version, `uv lock --project .behave`, `uv lock --check --project .behave`, `uv audit --locked --project .behave`, `tests/architecture/test_pins.py`, and the scenarios under `.behave/features/` still pass

## Relation to existing work

Needs nothing in the pool. It touches `.behave/` only, which no candidate edits; the four-browser seed
`tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` pins Selenium in the product root's
`dev` group and does not reach it. If the owner takes the exception instead, the seed retires with it
recorded where QC-40's exception path says, and no `move-the-pin` station is walked.

## Out (later / elsewhere)

The four browsers the end-to-end suite drives: they are the operator's installs at the current release, not a pin
(QC-40), so nothing here moves them. A dated advisory in `uv.lock`'s packages: the audit
`development-security` runs on every change answers those. The question whether the Python packet's
"no default on a collaborator" rule exempts the composition root: shared core's, filed as a finding.
