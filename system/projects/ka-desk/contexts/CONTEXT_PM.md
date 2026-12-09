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

`2026-12-09_keep-the-project-view-truthful` — the third change unit toward the open station
`look-and-read` (SDD § 6 S-1). It repairs the two defects the second unit shipped in the project view, which
the station's refine of 2026-12-09 handed on: *Where the project stands* stops drawing the open stations and
the seed from a held journey reading once the server no longer offers `read_journey`, and says they cannot
be shown yet instead; and the step line "Run: {run name}" loses the word "run", which `CONTENT.md` rejects.
The new words are the content seat's. Scope boundary: no scene with depth, no motion or pause, no
focus-start, reflow or offline-typeface work, no `look-and-read.spec.ts`, no QC-36 warn lines for the first
unit's adapters, and no sign-off; those are the next units on the same station. FDR fit: in-scope; it holds
the view to FDR R-21/R-68 (a part the server does not give says it cannot be shown) and moves no FDR line.
Product fit: the place-in-the-chain line already says it cannot be shown yet, as SDD v9 asks (RN-21), so it
is not this change's.
