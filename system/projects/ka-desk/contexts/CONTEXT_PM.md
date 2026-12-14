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

`2026-12-10_mark-every-change-of-state-live` — the sixth change unit toward the open station
`look-and-read` (SDD § 6 S-1). Every change of state the three readings report gets a mark with its
word and age in the part that changed. While motion is on it also gets the existing live-change rise, and
under pause or reduced motion it keeps the mark and word with no movement. Examples are a step appearing in
*Running now*, a station opening or being ticked, and the header and title words changing. Today only the
journey reading's withdrawal and return get a line. The content seat rewords "Open stations and picked
seed shown again", so it no longer reads as a seed being picked when none is. The change also adds the
timing proof: the scripted servers at tracker18's size and with 79 trail stations, and a committed test
showing a changed answer on screen within 2 seconds with no reload and no focus moved. Scope boundary: no
focus start, reflow or offline typefaces, QC-36 warn lines, `motion/index.ts` move, missing motion-rule
tests or sign-off. No waiting items, and no core QC-47 test, which still waits on the card installing
`cargo-modules`. FDR fit: in-scope. It delivers R-57 and R-61 for every change of state, as written, and
moves no FDR line. Product fit: a change line never names what the readings do not give, and nothing is
marked changed in a part that cannot be shown yet (station guardrail 3).
