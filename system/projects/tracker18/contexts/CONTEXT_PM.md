# CONTEXT_PM — per-project PM context for project tracker18

*The **per-project PM context**: the one thing a `pm:` session working `tracker18` should carry that the
project's `journey/` doesn't already hold — the current change from the PM's view (scope / FDR-fit /
product-fit). **One item**, not a log and not a journey mirror. It sits **below** the two PM loader layers
(`<CORE>/roles/loaders/pm_global.md` + `system/loaders/pm.md`) as a project-scoped read. Kept fresh by the
change lifecycle — `tobiishi-open` overwrites it when a change opens, `tobiishi-seal` marks it done (flips
its status to `Sealed`, retaining the content) — **not** hand-edited. The **only** per-role context setup stamps: no other role is stamped one. `project-stamp`
stamps this into each project's `contexts/CONTEXT_PM.md`.*

---

## Current change — PM view

**Status:** Sealed

`2026-11-19_behave-browser-build-note`, opened from the station `2026-11-19_measure-now` (item 1 of the seed `2026-11-19_move-the-behave-browser-pin`): one dated note in the project's `docs/` that names the Chromium build `playwright==1.65.1` installs and the lowest Playwright release whose Chromium carries the 2026-11-11 and 2026-11-17 Critical fixes, read from the vendor's feed, or says none does and asks the owner for the QC-40 dated exception. It is `nfdr` / `preserving`. The scope boundary is that the note is the only file added: the pin, `.behave/uv.lock`, the scenarios and every product file stay byte-identical, no browser is installed into the product's main checkout, and the exception is the owner's call, never taken here. Moving the pin is the next station's. It sits inside the product's NFDR (QC-40); the docs are all present (SDD, FDR, ADR, NFDR).
