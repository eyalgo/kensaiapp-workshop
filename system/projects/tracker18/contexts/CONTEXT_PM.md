# CONTEXT_PM — per-project PM context for project tracker18

*The **per-project PM context**: the one thing a `pm:` session working `tracker18` should carry that the
project's `journey/` doesn't already hold — the current change from the PM's view (scope / FDR-fit /
product-fit). **One item**, not a log and not a journey mirror. It sits **below** the two PM loader layers
(`<CORE>/roles/loaders/pm_global.md` + `system/loaders/pm.md`) as a project-scoped read. Kept fresh by the
change lifecycle — `tobiishi-open` overwrites it when a change opens, `tobiishi-seal` marks it done (flips
its status to `Sealed`, retaining the content) — **not** hand-edited. The **only** per-role context setup stamps: no other role is stamped one. `project-stamp`
stamps this into each project's `contexts/CONTEXT_PM.md`.*

---

## Current change — PM view

**Status:** Sealed

`2026-11-24_chrome-steps-wait-for-their-page`, opened from the station `2026-11-22_carried-e2e-through-browsers` (item 6 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`), the station's fourth unit after the third sealed at `c8a752db` with WebKit green: it makes the carried end-to-end tests pass in Chrome on every run. In one of four runs under load, two Chrome cases (`test_tasks.py` lines 96 and 129) failed with `NotOnPage` on the first step after `click_to_load`, so the load wait (`DrivenBrowser._wait_for_new_page`, the window mark and `readyState` check in `pages.py`, Chrome's adapter in `drivers.py`) accepted a document that did not yet hold the loaded page. The change finds which document and makes the load steps wait for the page the press loads, in every leg, with a test or a reproducing run that shows it. It is `nfdr` / `changing` / full lane (cause not yet known; timing). Scope boundary: the tracker's code and `images/` are not touched; tests are not loosened, skipped, rerun or branched on a browser or OS; no time-only wait, the wait bound unchanged; smoke test, release lines, start press and leg-start failures unchanged; clicks stay pointer presses (QC-89); network-off run, README and the new surface's tests stay out. FDR fit: inside ADR-0009, SDD v9 § 4 TS-1 and NFDR v29 QC-74, QC-82, QC-89; all four documents are present and no companion is open. Product fit: the station closes on bar 4's three passing runs in a row, and that run needs both images built and the WebKit build installed on the Mac.
