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

`2026-11-21_timed-run-out-of-the-suite`, opened from the station `2026-11-21_timed-run-out-of-the-suite` (item 3 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`): the four tests in `tests/integration/test_timed_run.py` that call `harness.main(tmp_path)` with no timer get a timer of their own, a layer-6 walk under `tests/architecture/` fails on any call of the harness's `main`, `measure_` or `timed_` functions that hands in no timer (NFDR QC-48), and `STAND_IN_DEADLINE_SECONDS` in `tests/integration/test_fresh_clone.py` is raised above 4 (RN-28). It is `nfdr` / `changing` / full lane — the full lane because the change is about timing. The scope boundary: the harness `tests/timed_run.py` and its 1-second bar stay as they are, no test asserts a speed, the card's `Test command:` is not edited, and the browser legs, the carried end-to-end tests and the README stay out. It sits inside NFDR version 21's QC-48 and RN-28; the docs are all present (SDD, FDR, ADR, NFDR). The deadline's new value is the developer's, above 4.
