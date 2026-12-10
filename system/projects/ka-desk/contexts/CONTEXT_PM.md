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

`2026-12-10_set-the-scene-moving-and-let-it-stop` — the fifth change unit toward the open station
`look-and-read` (SDD § 6 S-1). It creates `web/src/motion/`, the one place every animation starts, and
moves what this slice draws as DESIGN.md § Motion sets out: clouds (drawn new, as static sky objects, and
moved), rays and sun ring, water lines, the running ball's hop, the open station's lanterns, the scene's
turn toward the pointer, the panel entrance finished by the first input, and the live state change's mark.
It adds the "Pause motion" control in every screen and layer, and reads macOS reduced motion live through
`native-services`; either stops all motion with every word kept, and reduced motion overrides the toggle.
Pause is not saved. Scope boundary: no focus start, no reflow or offline typefaces, no timing proof, no
"shown again" wording fix, no QC-36 warn lines, no sign-off; no waiting animations or quieter background
motion, because nothing waits that this slice can show; no core QC-47 test, which waits on the card
installing `cargo-modules`. FDR fit: in-scope; it delivers R-57, R-59, R-60, R-61 and R-126 as written and
moves no FDR line. Product fit: motion never stands for a finish line, waiting item or seed the three
readings do not give (station guardrail 3), and the renderer still draws while motion only moves (SDD v10
RN-23).
