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

`2026-11-23_webkit-leg`, opened from the station `2026-11-23_webkit-leg` (item 5 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`): the end-to-end harness's Safari leg is replaced by headless WebKit through Playwright (ADR-0009). `playwright==1.65.2` pinned in the `dev` group and locked, with the pins test naming it; one new Playwright adapter module, the only one importing `playwright`, launching headless and opening `127.0.0.1`; a `webkit` leg on every machine, with no OS condition; `safaridriver`, Selenium's Safari constructors and `SafariDidNotStart` removed; an absent build failing the leg with the install command, the folder and `PLAYWRIGHT_BROWSERS_PATH` or the default; a `WebKit release: <version> (playwright <release>)` line; the QC-76 walk failing on a Playwright install call and the QC-82 walk losing its Safari exception. It is `nfdr` / `changing` / full lane, the whole station in one change. The scope boundary: the tracker's code, `test_smoke.py`'s body, the Chrome and Firefox legs, `images/` and `.behave/` are not touched; no test skips or branches on a browser or the OS; no test installs or fetches; the README, the carried tracker17 e2e files, the page-requests test and the network-off run stay out. It sits inside ADR-0009, SDD v8 § 4 RT-4 and TS-1, and NFDR v26 QC-39, QC-74, QC-76, QC-82 and QC-86; the docs are all present (SDD, FDR, ADR, NFDR). Product fit: bar 6 and the seal's Test command need the WebKit build installed on the Mac the run uses (`uv run playwright install webkit`, run once with the network on, after the pin lands) and both images built.
