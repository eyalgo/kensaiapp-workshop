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

`2026-11-19_build-the-repository`, opened from the station `2026-11-19_build-the-repository` (item 1 of the seed `2026-11-18_fresh-clone-test-builds-its-own-repository`): the fresh-clone test makes a folder, copies in the product's files as they stand on disk (skipping what `.gitignore` ignores and a tracked file deleted and not staged), keeps the product at `products/tracker18/`, makes a repository of it and clones that, so `git rev-parse` leaves the test. New stand-in cases (an uncommitted edit; a deleted, unstaged file) fail today and pass after, with a gitignored-file guard beside them. It is `nfdr` / `changing` / full lane. The scope boundary: only the test and its helpers change; the README, the NFDR and product code stay, and the data read (`_data_state`) is the next station's. It sits inside the product's NFDR § 9; the docs are all present (SDD, FDR, ADR, NFDR).
