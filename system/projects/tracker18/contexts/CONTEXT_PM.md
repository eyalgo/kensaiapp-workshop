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

`2026-11-21_browser-harness`, opened from the station `2026-11-21_browser-harness` (item 4 of the seed `2026-11-17_run-the-suite-in-four-browsers-offline`): one end-to-end fixture under `tests/e2e/` that starts the tracker and drives Chrome and Firefox from the images `images/build.sh` built (named by each definition's `# tracker18-image:` line) and Safari on the Mac through `safaridriver`, every page at `127.0.0.1` (QC-86); the runtime reached only through `DOCKER_HOST` or `/var/run/docker.sock`, read as the build command reads it (QC-88); a leg that cannot start fails naming the missing step and never skips (QC-82); one release line per browser; one smoke test per browser; the QC-76, QC-82, QC-86 and QC-88 walks and the two harness tests; and the card's `Test command:` ends again with the `tests/e2e/` run. It is `nfdr` / `changing` / full lane, the whole station in one change. The scope boundary: the tracker's code, its listener and `Host` check, `images/` and the build command are not touched, no test builds or pulls an image, and the carried e2e tests, the page-requests test and the README text stay out. It sits inside SDD v4 § 6 `first-board`, ADR-0008 and NFDR QC-76, QC-82, QC-86, QC-88; the docs are all present (SDD, FDR, ADR, NFDR). Product fit: bar 7's release lines need both images built and Safari's driver turned on (`safaridriver --enable`, the owner's password) on the machine the run uses.
