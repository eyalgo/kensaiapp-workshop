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

`2026-11-19_build-the-copy-from-disk`, opened from the station `2026-11-19_build-the-copy-from-disk` (item 1 of the seed `2026-11-19_behave-readme-scenarios-build-their-own-copy`): the Behave README scenarios stop cloning the checkout's last commit. `clone_repository` in `products/tracker18/.behave/features/readme_copy.py` builds its copy from the index's listing less the files missing on disk, the whole repository at each file's own path (tracker17's scenario needs it), made a repository in the scratch folder and cloned where the README's `git clone` names; its two docstrings stop naming a commit; one new Behave check fails against `main` for an uncommitted README edit and an unstaged deletion. It is `nfdr` / `changing` / small lane. The scope boundary: `readme_copy.py` and the new check only; `test_fresh_clone.py`, the README, the NFDR and product code are not edited, and no scenario reads or writes the checkout it started from. It sits inside the product's NFDR § 9; the docs are all present (SDD, FDR, ADR, NFDR).
