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

`2026-11-19_timing-under-load`, opened from the station `2026-11-19_timing-under-load` (item 2 of the seed `2026-11-18_steady-the-timed-run-tests`): the two timing tests in `products/tracker18/tests/integration/test_timed_run.py` made to hold under a loaded machine, either by moving them to a gate of their own or by keeping them in the suite and making them steady, the Tech Lead's call, written in the design. It is `nfdr` / `changing`. The scope boundary is the one-second limit and what the timed run measures unchanged, no assertion loosened, tracker17's copy untouched, and the harness's measurement seams left as the closed station landed them. It sits inside the product's FDR and the SDD; the docs are all present (SDD, FDR, ADR, NFDR).
