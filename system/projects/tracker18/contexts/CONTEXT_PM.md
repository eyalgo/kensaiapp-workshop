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

**Status:** Open

`2026-12-22_chrome-page-opens-under-load`, opened from the station `2026-12-22_chrome-page-opens-under-load` (item 7 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`), the station's first unit: it finds why a plain Chrome page open timed out in the card's whole Test command and fixes it where the cause is. In one of two runs of that command at `2cb37f48`, the first Chrome case failed on its first page open with `TimeoutException: Timed out receiving message from renderer`, the adapter's `open` raising `WaitedPastBound` after 15 seconds; the three e2e-only runs before it passed, so the e2e part running after ~4,200 other tests in one command, the Chrome container and the first open on a fresh browser are where to look. The change commits a file in its own folder naming the cause from evidence, lands the fix with a test or reproducing run, and keeps three consecutive passing runs of the card's command. It is `nfdr` / `changing` / full lane (cause not yet known); size not shown, set beside the sealed `2026-11-24_chrome-steps-wait-for-their-page` and not clearly bigger. Scope boundary: the 15-second bound unchanged (a cause only a longer bound removes is a finding, not a fix); no run repeated or set aside; no test loosened, skipped, retried or branched on a browser (QC-82); `open`, `go` and `reload` change only where the cause is (CP-864); steps after a page helper, WebKit's start press, pins and images stay; network-off run, README and QC-90's stand-ins stay out. FDR fit: inside ADR-0009, SDD § 4 TS-1 and NFDR QC-82; SDD, FDR, ADR and NFDR are all present and no companion is open. Product fit: the station closes on three passing runs in a row, which need both images built and the WebKit build installed on the Mac.
