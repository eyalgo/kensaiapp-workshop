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

`ka-desk · tobiishi · 2026-12-25_both-panel-columns-stand-straight` — the project view's left panel
column stands straight, as `DESIGN.md` version 12 rules (the *Panel columns* row, RN-16): no panel column
turns, left or right, at any window width. It takes up the work of the dropped
`ka-desk · tobiishi · 2026-12-25_stand-the-left-column-straight`, whose developer edited the Behave
scenarios and so could not close. Scope boundary: the developer changes one stylesheet rule, its comment,
the frame test and the look-and-read browser test. QA alone changes the scenarios, in its own step. Not in
it: the finished steps' blue stones (a separate capability, next on this station) and the real-Mac sign-off
(`ka-desk · shukuba · 2026-12-08_look-and-read`).
FDR fit: in-scope — PD-7 lets the look depart from the approved screens at the owner's word, which RN-16
records, and no FDR rule moves. Feature, changing, full lane, size not shown (about 7 files, none new).
Product fit: both panel columns face straight out of the window, and only the scene behind them turns.
