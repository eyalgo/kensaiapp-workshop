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
**Status:** Dropped

`ka-desk · tobiishi · 2026-12-25_stand-the-left-column-straight` — the project view's left panel column
stands straight, as `DESIGN.md` version 12 rules (the *Panel columns* row, RN-16): no panel column turns,
left or right, at any window width. One stylesheet rule loses its turn, and the three tests and the words
that pin the old turn move with it. Scope boundary: the left column's turn and its comment, the vitest
frame case, the look-and-read browser test, and two Behave features with their steps. Not in it: the
finished steps' blue stones (a separate capability, next on this station) and the real-Mac sign-off
(`ka-desk · shukuba · 2026-12-08_look-and-read`).
FDR fit: in-scope — the approved look is S-1's, and no FDR behaviour moves. Feature, changing, small lane,
size not shown (7 files, none new, set beside the sealed small change of 6 files). Product fit: both panel
columns face straight out of the window, and only the scene behind them turns.
