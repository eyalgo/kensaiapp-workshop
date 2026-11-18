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

`2026-11-18_carry-tracker17-code`, opened from the station `2026-11-18_carry-the-code`: copy tracker17's tracker into `products/tracker18/` and run it on 8018, carrying items 1 to 9 of the station's reached-when. It is `feature` / `changing`. The scope boundary is tracker17's rules and look unchanged, nothing imported from tracker17 (ADR-0007), and no e2e, Selenium or design-system work, which belong to the sibling seeds. Item 10, the owner's by-hand AC-22 check, stays with the owner after the seal and is written under `## Owner's check` in the station file before the close. It sits inside the product's FDR and the SDD slice `first-board`; the docs are all present (SDD, FDR, ADR, NFDR).
