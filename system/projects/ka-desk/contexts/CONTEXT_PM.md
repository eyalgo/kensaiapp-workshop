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

`2026-12-09_open-a-named-project-and-read-it-live` — the second change unit toward the open station
`look-and-read` (SDD § 6 S-1). It connects ka-desk to the instance's journey server and lets the owner
name one project in the "Project name" field, open it on `read_journey` alone, and see its parts from the
three readings kept live within 2 seconds: running now, where it stands, the places the server cannot fill
saying so, the trail's counts, what waits, header and window title words, copy controls, the lost server
marked old and recovering, and reopening on the last-open project, with scripted servers and a timing test.
Scope boundary: no scene with depth, no motion or pause, no focus-start, reflow or offline-typeface work,
no `look-and-read.spec.ts`, no QC-36 warn lines for the first unit's adapters, and no sign-off; those are
the next units on the same station. FDR fit: in-scope; it delivers part of the behaviour
`products/ka-desk/docs/fdr.md` binds through S-1's *Traces to* and moves no FDR line. Product fit: a
refused reading is shown in the server's words and judged as neither a wrong name nor a folder that is not
an instance, because today's server cannot tell the two apart (SDD § 3, RN-18, RN-20).
