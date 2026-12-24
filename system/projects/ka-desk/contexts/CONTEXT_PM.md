# CONTEXT_PM — per-project PM context for project ka-desk

*The **per-project PM context**: the one thing a `pm:` session working `ka-desk` should carry that the
project's `journey/` doesn't already hold — the current change from the PM's view (scope / FDR-fit /
product-fit). **One item**, not a log and not a journey mirror. It sits **below** the two PM loader layers
(`<CORE>/roles/loaders/pm_global.md` + `system/loaders/pm.md`) as a project-scoped read. Kept fresh by the
change lifecycle — `tobiishi-open` overwrites it when a change opens, `tobiishi-seal` marks it done (flips
its status to `Sealed`, retaining the content) — **not** hand-edited. The **only** per-role context setup stamps: no other role is stamped one. `project-stamp`
stamps this into each project's `contexts/CONTEXT_PM.md`.*

---

## Current change — PM view
**Status:** Sealed

`ka-desk · tobiishi · 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules` — move the motion
controller out of `web/src/motion/index.ts` into its own module, `index.ts` keeping re-exports only,
and add the two motion-rule tests the fifth unit's audit found missing: a finished forwards-filling
animation (the pointer turn) is still stopped, and a removed scene's recurring motions are cancelled.
Scope boundary: no behaviour changes and no importer's path moves. Reflow and typefaces, the core's
ledger and line-rise evidence, QC-36, the panel remarks and the sign-off stay the station's later work
(`ka-desk · shukuba · 2026-12-08_look-and-read`).
FDR fit: in-scope — it touches no FDR behaviour; the governing entries are NFDR QC-9, QC-13 and QC-47.
Refactor, preserving, small lane. Product fit: the motion that pause and reduced motion must stop is
now held by tests that fail if either rule is lost.
