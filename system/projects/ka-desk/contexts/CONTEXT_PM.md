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

`ka-desk · tobiishi · 2026-12-24_keep-the-header-word-and-show-a-loss-at-once` — fix the two older
behaviours the tenth unit's review proved about a lost server: the header and window title keep "State
cannot be shown yet", marked old, when the server is lost after `read_walk_states` was withdrawn (the
owner's ruling of 2026-12-24), instead of going back to "Walk running"; and a server lost during an
opening's reading marks the open project lost at once, not half a second later.
Scope boundary: those two states only, with no new words. *Running now* keeps its sealed rule (CP-114).
Reflow and typefaces, the rule-discrimination evidence, QC-36, the motion assembly, the two motion-rule
tests, the panel remarks and the sign-off stay the station's later work (`ka-desk · shukuba ·
2026-12-08_look-and-read`, its note after the tenth unit).
FDR fit: in-scope (R-50, R-102; UX-I17, UX-I18, which S-1 traces). Bug, full lane: the loss during an
opening is timing ground. Product fit: after this, a lost server never makes the header claim a walk
is running that it was not showing just before.
