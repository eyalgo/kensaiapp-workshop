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

`ka-desk · tobiishi · 2026-12-23_mark-step-and-reading-changes-live` — mark the two changes of state
that still redraw silently: the running step changing gets a movement in the scene (UXD UX-F2 step 5),
and `read_change_step` or `read_walk_states` being withdrawn or returning gets a word with its age and,
with motion on, a movement, as `read_journey` already does. Pause and reduced motion keep the word
with no movement. Also adds the missing key assertion for pending, refused and superseded openings.
Scope boundary: FDR R-57 and R-61 for those two kinds only; the standing mark keys and ages are kept,
and no scene object is added for a chain the readings do not give. Reflow and typefaces, QC-36, the
motion assembly, the two motion-rule tests, the panel remarks and the sign-off stay the station's later
work (`ka-desk · shukuba · 2026-12-08_look-and-read`, Reached when and Guardrail).
FDR fit: in-scope (R-57, R-61; the station's 2026-12-14 deferrals). Full lane: core and view both
move, and the words are the content seat's. Product fit: answers the owner's "when the step switched,
the refresh was weird" (`system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md`).
