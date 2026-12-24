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

`ka-desk · tobiishi · 2026-12-24_show-the-picked-seed-by-its-name` — *Where the project stands* shows
the picked seed by its name, not its file name: a seed held as a folder reads the folder's name, not
`seed.md`, and a seed held as one file reads without its `.md` ending. The four-step rule and every case
are fixed in the request; the line's path, the words' names and the public-item list stay as they are.
Scope boundary: one function in `stands.rs` and its tests. It is the one owner's remark on the panels the
product's documents support. The others (a short station card, shortened paths, grouped "cannot be shown
yet" lines, an unturned or self-scrolling panel, a different status at a glance) each go against a stated
rule in UXD, CONTENT, DESIGN or S-1, and the request names each rule. Changing those documents is for a
refine to raise as companion items, not for a unit. The trail band already sits clear of the water. After
this the station has the owner's real-Mac sign-off left, unless a refine sends a remark back through the
documents (`ka-desk · shukuba · 2026-12-08_look-and-read`).
FDR fit: in-scope — UXD UX-F3 and UX-S5 ask for the seed's name; no FDR behaviour moves. Bug, changing,
small lane. Product fit: the owner reads which seed is being worked, in its own words.
