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

`2026-11-23_webkit-start-press-and-date-field`, opened from the station `2026-11-22_carried-e2e-through-browsers` (item 6 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`), the station's third unit after the second sealed with Chrome and Firefox green and the WebKit cases deferred: it makes the carried end-to-end tests pass under `webkit` on every run. Three parts, one capability: the start press on a bare page in every leg with a bounded relaunch and a launch count on each release line, failing once and naming the fault when every launch misses (NFDR v27 QC-82, restated), with the `pytester` test and the no-skip walk's rerun rule; the new QC-89 walk forbidding dispatched, forced or scripted clicks; the WebKit adapter's `fill` leaving an emptied date field submittable (CP-803); and `test_tasks.py`'s docstrings naming QC-36 (CP-821). It is `nfdr` / `changing` / full lane. Scope boundary: the tracker's code and `images/` are not touched; tests are not loosened, skipped, rerun or branched on a browser or OS; release lines change only by gaining the launch count; the network-off run, the README and QC-11's `domain/` docstrings stay out. FDR fit: inside ADR-0009 (Accepted, unchanged), SDD v9 § 4 TS-1 and NFDR v27 QC-74, QC-82, QC-89; all four documents are present and no companion is open. Product fit: the missed-press answer is a stand-in's, not the owner's (NFDR RN-36, trail cycle 23); bar 4 needs both images built and the WebKit build installed on the Mac.
