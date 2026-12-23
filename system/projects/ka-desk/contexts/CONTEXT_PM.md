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

`ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line` — repair the
keyboard opening of the read-only project view: focus starts on its leading waiting line, visible
before and during entrance, with keyboard progression, project-list return and live-focus preservation
proved together. Scope is this one keyboard-reading operation; preserve live mark keys and ages and
the station's read-only/server-owned-facts guardrails. Reflow, offline fonts, state transitions,
logging, structural cleanup, architecture checks and native sign-off remain outside this unit
(`ka-desk · shukuba · 2026-12-08_look-and-read`, Reached when and Guardrail).
FDR fit: in-scope under R-65/R-109, retaining R-124/R-126
(`products/ka-desk/docs/fdr.md:188,217,224-225`). Full lane: focus representation/progression needs
specification/design and entrance proof touches timing. Product fit: the qualified waiting line is
readable without pretending the server supplies waiting items (`products/ka-desk/docs/UXD.md:448,458`).
