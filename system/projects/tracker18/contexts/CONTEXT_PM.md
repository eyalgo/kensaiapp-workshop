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

`2026-11-19_drop-the-data-read`, opened from the station `2026-11-19_drop-the-data-read` (item 2 of the seed `2026-11-18_fresh-clone-test-builds-its-own-repository`): the fresh-clone test stops reading the operator's saved tasks. `_data_state` and the `data` / `before` lines and the closing `assert` that feed it are removed from `test_fresh_clone.py`, and any docstring this makes false is corrected. It is `nfdr` / `changing` / small lane, with no case red at open (two greps are the proof). The scope boundary: only the test and its helpers change; the first-line check, the first-run-page check and the two `DEFAULT_LOCATION` tests stay as they are, being what replaces the read; the README, the NFDR and product code are not edited. It sits inside the product's NFDR § 9; the docs are all present (SDD, FDR, ADR, NFDR).
