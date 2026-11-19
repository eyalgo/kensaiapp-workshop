# 宿場 Shukuba — which Chromium build the `.behave/` pin installs, and which release carries the fixes

*Item 1 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin`. Slug: `measure-now`.*

## What it is

The `.behave/` manifest pins `playwright==1.65.1`, and the earlier measurement-seams change found that this installs Chromium 158.0.8127.18, behind two Chrome Stable updates with Critical fixes (2026-11-11 and 2026-11-17). Before any pin moves, this leg measures: which Chromium build 1.65.1 installs, and which is the lowest Playwright release whose Chromium carries both sets of fixes, read from the vendor's own release feed. It writes the answer as one dated note, so the next station (`move-the-pin`) takes its target from the note rather than from memory. It changes no pin, no lock file and no product file. Where no release carries the fixes, the note says so and the owner is asked for the QC-40 exception, and the seed stops here.

## Reached when

A file named `<YYYY-MM-DD>_behave-browser-build.md` sits directly in `system/projects/tracker18/docs/`. Before this station no file in that folder has that name suffix, so the bar fails today (`ls system/projects/tracker18/docs/*_behave-browser-build.md` finds nothing now). The note, read cold, carries all of:

1. The Chromium build `playwright==1.65.1` installs, as a full version number, with the vendor-feed line (URL and quoted text) it rests on.
2. The lowest Playwright release whose Chromium carries the 2026-11-11 and 2026-11-17 Critical fixes, with its Chromium build and the Chrome Stable release lines that show both fixes are in that build — or the sentence "no Playwright release carries both", with the newest release checked and its build.
3. A date the feed was read.
4. Where item 2 says none does, a request to the owner for the QC-40 dated exception, named as the owner's call.

`git status` shows only that note added in the station's change; `products/tracker18/.behave/pyproject.toml` and `products/tracker18/.behave/uv.lock` are byte-identical to their state before it.

## Guardrail

- The pin, the lock file and the scenarios stay as they are: moving the pin is the next station's work.
- The note records what the vendor feed says; it does not take the exception. The exception is the owner's.
- No browser is installed into the product's main checkout; anything run to measure runs in a disposable copy.
- **Not here:** moving the pin and relocking (`tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin`, item 2, `move-the-pin`); the four end-to-end browsers, which are the operator's installs (`tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`).
