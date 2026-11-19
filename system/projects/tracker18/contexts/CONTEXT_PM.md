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

`2026-11-19_pin-selenium-and-fetch-drivers`, opened from the station `2026-11-19_drivers-and-pins` (item 1 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`): `selenium` joins the `dev` group in `products/tracker18/pyproject.toml` at an exact pin with `uv.lock` moved by `uv lock`, and a new `products/tracker18/tests/e2e/fetch_drivers.py` fetches the Chrome, Edge and Firefox drivers that are installed into `~/.cache/selenium`, one line per browser saying fetched or cached (Safari never fetched). It is `nfdr` / `changing` / full lane. The scope boundary: the pin, the lock and the one script only; no browser session, no test, no `SE_OFFLINE`, nothing collected by pytest in `tests/e2e/`, and the harness, release lines, Test command and README are later items. It sits inside SDD § 4 RT-4 and § 6 `first-board`; the docs are all present (SDD, FDR, ADR, NFDR).
