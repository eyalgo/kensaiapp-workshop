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

`ka-desk · tobiishi · 2026-12-24_prove-the-mark-ledger-and-rise-rules` — give each of nine change-mark
rules a test that fails when that rule alone is removed: five in the core's ledger (`ChangeMarks::mark`:
the reset for another project, mark keys counting on across it, a lost drawing marking nothing, each
answer compared only with its own source, a group's first drawing marking nothing) and four in the page's
rise path (`web/src/view/project-view.ts`: no rise on the first drawing, none for a line drawn again after
a loss, a lost update keeping the last keys, a mark rising only when its key was nowhere on the view just
before). An existing case that already tells a rule apart is named, not duplicated. Scope boundary: tests
only, no production file, no existing test edited to pass; a red case is a finding, not a fix. Reflow and
typefaces, QC-36, the panel remarks and the sign-off stay the station's own
(`ka-desk · shukuba · 2026-12-08_look-and-read`).
FDR fit: in-scope — it touches no FDR behaviour; it closes the proof gap the sixth unit's implementation
audit named. Refactor, preserving, small lane. Product fit: the live marks the owner reads are held by
tests that fail if any one of their rules is lost.
