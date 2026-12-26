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

`ka-desk · tobiishi · 2026-12-26_keep-finished-steps-as-blue-stones` — while a project is open, ka-desk
keeps the steps of the change in flight it saw running, and shows the ones the walk has gone past as a
blue stone in the scene and the word `done` in the parts (UXD UX-F2 steps 3 and 4), under `CONTENT.md`'s
*A kept step* rule. Scope boundary: steps ka-desk saw since the project opened, for the current change
only, nothing kept between launches; a step from before opening or still to come gets nothing, and the
last step is never called done. Not in it: the whole chain at once (waits on the journey server) and the
real-Mac sign-off (`ka-desk · shukuba · 2026-12-08_look-and-read`), which comes after this unit.
FDR fit: in-scope — UX-F2 already asks for the done stones and CONTENT.md version 4 gives their word; no
FDR rule moves. Feature, changing, full lane, size not shown (about 18 files, about 3 new).
Product fit: the path of finished steps the owner missed at the 2026-12-25 trial comes back as blue stones.
