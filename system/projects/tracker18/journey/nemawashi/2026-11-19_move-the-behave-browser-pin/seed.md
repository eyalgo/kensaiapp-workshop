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

- [x] measure-now — a dated note in the project's `docs/` names the Chromium build `playwright==1.65.1` installs, the lowest Playwright release whose Chromium carries the 2026-11-11 and 2026-11-17 fixes (or says none does), and the vendor-feed lines it rests on; where none does, the owner is asked for the exception and the seed stops here
- [ ] owner-call — walked by the owner: `products/tracker18/docs/nfdr.md` carries a Review Note numbered RN-19 or later that records the owner's dated answer on the `.behave/` browser build under QC-40 — the dated exception with its reason, the browser-driving library replaced or removed, or the pin left to move once a Playwright release carries both sets (`grep -n "RN-19" products/tracker18/docs/nfdr.md` finds nothing today); the answer reaches the NFDR through its companion's item, and where it is the exception, `move-the-pin` is not walked

## Relation to existing work

Re-cut by the PM on 2026-11-19, two stations kept. `measure-now`'s bar was an activity and is now a dated note a fresh session can open, with the no-release case named so the exception path has a stopping place (defect 1, defect 6). `move-the-pin`'s bar now requires the pin to differ from `1.65.1`, so it fails today; the `uv` commands, `test_pins.py` and the scenarios pass before the work and are guards beside that check (defect 1).

Refined by the PM on 2026-11-19, after `tracker18 · tobiishi · 2026-11-19_behave-browser-build-note`. Added `owner-call` before `move-the-pin`: the dated note `system/projects/tracker18/docs/2026-11-19_behave-browser-build.md` found no Playwright release carrying both sets (newest checked 1.65.2, Chromium 159.0.8154.6), so `move-the-pin`'s bar names a release that does not exist and cannot be met where it stands (shape 6), and QC-40's other paths (tracker17 `nfdr.md` lines 493-495: replace or remove, or the owner's dated exception in a Review Note) are the owner's, so the route stops at a station only the owner walks. `move-the-pin` now opens only after that answer leaves the pin to move, and re-reads the feeds on its own day, because the note's "none" rests on the absence of a Chrome line naming branch 158 or 159 for the sets (the developer's closing commit `2875620`, "the one thing most likely to bite").

Re-cut by the PM on 2026-11-19, after the owner's answer. Dropped `move-the-pin`, which was walked only where `owner-call`'s answer left the pin to move: the owner took the dated exception (`products/tracker18/docs/nfdr.md` RN-20, version 11, folded from `products/tracker18/docs/trail/architecture/cycle-7.md` § 3.1), so by this seed's own route the station is not walked. Moving the pin once a Playwright release carries both sets is what ends that exception (RN-20, by 2027-01-15), and QC-40's review at `development-design` watches for it; it is not this seed's.

Needs nothing in the pool. It touches `.behave/` only, which no candidate edits; the four-browser seed
`tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` pins Selenium in the product root's
`dev` group and does not reach it. If the owner takes the exception instead, the seed retires with it
recorded where QC-40's exception path says, and no `move-the-pin` station is walked.

## Out (later / elsewhere)

The four browsers the end-to-end suite drives: they are the operator's installs at the current release, not a pin
(QC-40), so nothing here moves them. A dated advisory in `uv.lock`'s packages: the audit
`development-security` runs on every change answers those. The question whether the Python packet's
"no default on a collaborator" rule exempts the composition root: shared core's, filed as a finding.
