# Change request — 2026-11-19_behave-browser-build-note

*The PM-minted intake for one **飛び石 Tobiishi**, opened from the station `2026-11-19_measure-now` (item 1 of the seed `2026-11-19_move-the-behave-browser-pin`).*

---

**Request:** Measure which Chromium build the `.behave/` pin installs, and which Playwright release is the lowest to carry the recent Chrome Critical fixes, and write the answer down as one dated note. The `.behave/` manifest pins `playwright==1.65.1`, which installs Chromium 158.0.8127.18, behind two Chrome Stable updates with Critical fixes (2026-11-11 and 2026-11-17). NFDR QC-40 gives a Critical advisory 30 days, so the pin has to move, or the owner has to record a dated exception, by 2026-12-11. The next station moves the pin, and it takes its target from this note, so the note has to say it plainly.

Add one file, `system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md`, where the date is the day the feed is read. Read cold, it carries:

1. The full Chromium version number that `playwright==1.65.1` installs, with the vendor-feed line it rests on (the URL and the quoted text).
2. The lowest Playwright release whose Chromium carries the 2026-11-11 and 2026-11-17 Critical fixes, with its Chromium build and the Chrome Stable release lines that show both sets of fixes are in that build. If no release carries both, the note says "no Playwright release carries both" instead, and names the newest release checked and its build.
3. The date the feed was read.
4. Where item 2 says none does, a request to the owner for the QC-40 dated exception, named as the owner's call. The note records what the feed says. It does not take the exception.

Read the build and the fixes from the vendor's own release feed, never from memory. Anything that has to run to measure (for example installing a browser) runs in a disposable copy of the product, never in its main checkout.

What must not be weakened: the pin, the lock file and the scenarios stay exactly as they are, and moving the pin is the next station's work. `products/tracker18/.behave/pyproject.toml` and `products/tracker18/.behave/uv.lock` are byte-identical to their state before the change. No product file changes, no browser is installed into the product's main checkout, and the four end-to-end browsers are not touched. The change adds that one note and nothing else to the repository.

**Sizing:** one capability, the QC-40 measurement of the browser build, accepted when the dated note sits in the project's `docs/` and carries the four points above. Its source is the station's reached-when. It turns no red case green: the station's bar is a file that does not exist today, not a failing test. It fits one flow, and the pin move after it is a separate capability with its own acceptance boundary, held by the next station.

**Category:** nfdr
**Behaviour:** preserving
**Classified because:** the station's reached-when adds a dated measurement note to the project's docs, driven by NFDR QC-40, and leaves the pin, the lock file and every product file byte-identical; no behaviour the suite pins, public name, or enforcement-command report changes.

---

**Sealed:** 2026-11-19 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
