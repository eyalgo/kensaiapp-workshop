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

`2026-11-20_browser-images`, opened from the station `2026-11-20_browser-images` (item 2 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`): the Chrome and Firefox image build definitions under `products/tracker18/`, each from an exact-tag base image with the vendor's signed browser package and the matching driver, the one command that builds both, a layer-6 test that fails on a step turning a signature or certificate check off (QC-87), and the removal of `tests/e2e/fetch_drivers.py` and `tests/architecture/test_driver_fetch.py`. It is `nfdr` / `changing` / full lane. The scope boundary: no test builds, pulls or starts an image, no browser fixture or run, no release line, and the README text, the tracker's own code and the harness stay out. It sits inside SDD § 4 RT-4 and § 6 `first-board`, ADR-0008 and NFDR QC-87 and QC-88; the docs are all present (SDD, FDR, ADR, NFDR). The base image's choice is `development-design`'s.
