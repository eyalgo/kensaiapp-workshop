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

`ka-desk · tobiishi · 2026-12-24_warn-where-two-adapters-continue-silently` — make the two `ka-desk-app`
adapters that continue past a failure without a word write QC-36's `warn` line: `instance_core` when
`fs::canonicalize` fails and it keeps the folder as given (`InstanceCoreFiles` gains `new(log)`, wired
from `main.rs`, with the public-item list updated), and `login_environment`'s `read_kept` when a read
fails and it keeps what it read. Each warning's names and fields are fixed in the request, with a case
for each. Scope boundary: the two adapters return what they return today; no new thread, lock or wait;
the test bridge's unreachable 500, the journey transport's close and `tool_finder` stay as they are, with
the reason given. Item 8's reflow and offline typefaces are already held by tests, so the panel remarks
and the owner's real-Mac sign-off are what the station has left after this
(`ka-desk · shukuba · 2026-12-08_look-and-read`).
FDR fit: in-scope — it touches no FDR behaviour; it meets NFDR QC-36's adapter clause. Nfdr, changing,
small lane. Product fit: every failure ka-desk continues past leaves a readable line in the Mac's log.
