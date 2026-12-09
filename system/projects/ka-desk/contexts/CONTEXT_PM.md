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

`2026-12-08_add-an-instance-on-first-use` — the first change unit toward the open station `look-and-read`
(SDD § 6 S-1). It wires the Tauri window and lets the owner get one instance onto ka-desk's list on first
use: the missing-tools check, the first-use screen and folder chooser, core discovery as host or satellite
or by the owner's choice, "Remove from the list", and the one setting with a damaged file set aside.
Scope boundary: no journey server connection, no "Project name" field, no project view, scene or motion;
those are the next units on the same station. FDR fit: in-scope; it delivers part of the behaviour
`products/ka-desk/docs/fdr.md` binds through S-1's *Traces to* (UX-F6 steps 3–6 and 8, UX-S10, UX-S12,
UX-S13) and moves no FDR line. Product fit: the folder is listed as chosen because today's server cannot
say whether a folder is an instance (SDD § 6 S-1 *Rests on*, RN-18), so ka-desk judges nothing from the
folder's files.
