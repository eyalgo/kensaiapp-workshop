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

`2026-11-23_carried-e2e-through-browsers`, opened from the station `2026-11-22_carried-e2e-through-browsers` (item 6 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`), the station's second unit after the first was dropped on the owner's "Use WebKit." ruling: tracker17's four end-to-end files that apply (`test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py`, `test_start_command.py`) are carried into tracker18 under the same file and test names, the browser-driven ones running under `chrome`, `firefox` and `webkit` on every machine, with `DrivenBrowser` and the three legs' adapters gaining the clicks, typing, reads and waits the tests need, and the tests naming no Playwright or Selenium type. It is `nfdr` / `changing` / full lane, the whole station in one change. The scope boundary: the tracker's code and `images/` are not touched; the smoke test, release lines and leg-failure messages do not change; no test skips or branches on a browser or the OS; a test is left out only where the SRS or FDR changed its behaviour, named in the spec; the page-requests test, the network-off run, the README and the stand-ins' contract suite stay out. It sits inside ADR-0009, SDD v8 § 4 RT-4 and TS-1, and NFDR v26 QC-74, QC-76, QC-82, QC-86 and QC-88; the docs are all present (SDD, FDR, ADR, NFDR). Product fit: the dropped unit's branch `2026-11-22_carried-e2e-through-browsers` is kept as prior work (Chrome and Firefox passed at `fc461c75`); bar 4 and the seal's Test command need both images built and the WebKit build installed on the Mac (present on 2026-11-23).
