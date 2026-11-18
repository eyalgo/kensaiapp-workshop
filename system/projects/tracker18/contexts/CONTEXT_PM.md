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

`2026-11-18_measurement-seams`, opened from the station `2026-11-18_measurement-seams` (item 1 of the seed `2026-11-18_steady-the-timed-run-tests`): `main` in `products/tracker18/tests/timed_run.py` takes its measurements as handed-in parameters, and the four `monkeypatch.setattr(harness, …)` sites in `tests/integration/test_timed_run.py` pass hand-written fakes instead. It is `nfdr` / `changing`. The scope boundary is the one-second limit and what the timed run measures unchanged, tracker17's copy untouched, and the two timing-under-load tests left to the next station. It sits inside the product's FDR and the SDD; the docs are all present (SDD, FDR, ADR, NFDR).
