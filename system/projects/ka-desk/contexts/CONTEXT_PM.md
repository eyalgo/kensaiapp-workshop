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

`ka-desk · tobiishi · 2026-12-30_write-the-step-name-on-each-stone` — opened by hand on the owner's words of
2026-12-30, amended the same day after the sketch, with no station behind it: every stone in the project
screen's scene carries its own step's name in plain words ("Code Integrity", and "Design Audit" for a
running audit), made by the core beside the server's name, white on a blue (done) stone and blue on a
light (running) stone, readable whole in the 1440 by 900 and 960 by 900 windows on the 17-stone path; the
stones grow and stand in rows of about three, *Running now* names a lone running audit's run, and
`docs/DESIGN.md` and `docs/CONTENT.md` change with it.
Scope boundary: the project screen's scene and that one panel line; not dropping *Running now* (a later
change), not the instance screen, no stones for steps still to come, no names on the posts, no edit
under `.behave/` (QA's).
FDR fit: in-scope — no FDR rule moves. Feature, changing, full lane, planned by `ad-hoc-plan` in eight
tasks, size not shown.
Product fit: the owner reads which step each stone is without turning to the panels.
