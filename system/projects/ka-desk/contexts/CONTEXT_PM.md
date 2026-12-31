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
**Status:** Open

`ka-desk · tobiishi · 2026-12-31_drop-running-now-from-the-project-screen` — opened by hand on the owner's
words of 2026-12-30, "I meant only to drop *Running now*", with no station behind it: the project screen
goes from five parts to four. The change in flight stands beside the open station, its steps show on the
stones and are given in words to screen readers, and one word beside the change's name says which step
changed. What the journey server does not give says it can't be shown yet, and nothing waits on it.
Scope boundary: the *Running now* part and what replaces it; not the header saying both states, which no
reading can produce today, not the next move panel, not the stop, not the instance screen, no edit under
`.behave/` by the developer (QA's).
FDR fit: in-scope — FDR version 15 already asks for it (R-15 to R-17, R-131, R-133, R-135, R-136, R-139).
Feature, changing, medium lane, size not shown.
Product fit: the owner reads what runs from the stones and the change's name, with no panel saying it twice.
