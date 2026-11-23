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

**Status:** Dropped

`2026-11-22_carried-e2e-through-browsers`, opened from the station `2026-11-22_carried-e2e-through-browsers` (item 5 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`): tracker17's `test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py` and `test_start_command.py` carried into `products/tracker18/tests/e2e/` under the same file and test names, the browser-driven ones run through the harness's `browser` fixture under `chrome`, `firefox` and `safari`, and `test_start_command.py` run once. `DrivenBrowser` and its seam gain the click, type, read and wait methods the tests need, and the tests name no Playwright or Selenium type (QC-74). It is `nfdr` / `changing` / full lane, the whole station in one change. The scope boundary: the tracker's code and `images/` are not touched; the smoke test, release lines and leg-failure messages stay as they are; no test is loosened, skipped or branched on a browser (QC-82); a tracker17 test is left out only where tracker18's SRS or FDR changed its behaviour, named in the spec with the row; the page-requests test, the network-off run, the README text and tracker17's other e2e files stay out. It sits inside SDD § 6 `first-board` ("Both suites pass, in every supported browser") and NFDR QC-74, QC-76, QC-82, QC-86 and QC-88; the docs are all present (SDD, FDR, ADR, NFDR). Product fit: bar 4 needs both images built and Safari's driver turned on (it is on, per the last refine) on the Mac the run uses.
