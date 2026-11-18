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

`2026-11-18_write-setup-instructions`, opened from the station `2026-11-18_setup-instructions`: finish the setup instructions in `products/tracker18/README.md` in UXD UX-S1's order, and add an integration test that follows them in a fresh clone of the repository and sees the tracker answer on 8018. It is `feature` / `changing`. The scope boundary is tracker17's rules and look unchanged, nothing imported from tracker17 (ADR-0007), no browser, e2e, theme or pause text in the README, and no design-system or e2e work, which belong to the sibling seeds. It sits inside the product's FDR and the SDD slice `first-board`; the docs are all present (SDD, FDR, ADR, NFDR).
