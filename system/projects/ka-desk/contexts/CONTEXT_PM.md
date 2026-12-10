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

`2026-12-10_draw-the-scene-and-the-turned-columns` — the fourth change unit toward the open station
`look-and-read` (SDD § 6 S-1). It gives the project view the approved look without motion: the scene with
its depth behind the parts (water and horizon; stones for the change's steps, a gate for the open station,
posts for the stations ahead, drawn only from the three readings), the two columns turned toward the
centre, and the trail band at the bottom centre. It also creates `web/tests/e2e/look-and-read.spec.ts`,
which the machine bar names. The look is the design seat's call from DESIGN.md; any new words are the
content seat's. Scope boundary: no motion, no pause control, no reduced motion, no focus start, no offline
typefaces, no timing proof, no QC-36 warn lines, no fix of the "shown again" wording, and no sign-off; those
are the next units on the same station. FDR fit: in-scope; it presents what FDR already requires and moves
no FDR line. Product fit: the finish line and the seeds not yet picked stay undrawn in the scene, because the
server does not give them, which the station's guardrail 3 requires.
