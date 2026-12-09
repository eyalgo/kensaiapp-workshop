# Deferred Decisions — open-a-named-project-and-read-it-live

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry below is a record gap handed on by `development-specs`. Paths are relative to the product's folder, which `system/projects/ka-desk/project.md` `Product path:` names. Downstream stages append their own entries here.

---

## The scene, motion and the approved look's dressing of the project view — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-57 to R-61, R-126, R-127, PD-7; UXD UX-S14, UX-I7, UX-I8, UX-I16, UX-I19; NFDR QC-13's motion tests; SDD § 6 S-1, *Reached when* ("The project view opens in the approved look: the scene with its depth, the panels and the trail band", "Pause and macOS reduced motion each stop all motion")
**Product today:** no motion part and no scene: `web/src/` holds no `motion/` (adbdc8bc)
**Why not this change:** the request rules it out: "Not in this change … the scene with its depth and the approved look's dressing of these parts, the `motion-controller`, pause and macOS reduced motion"
**Owner:** none — for shukuba-refine
**Status:** open

## Where focus starts on the project view, and its visibility there — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-65, R-109; UXD UX-I14 (the first stop), UX-A5; SDD § 6 S-1, *Reached when* ("Focus is visible and starts on the leading line")
**Product today:** no project view: `crates/ka-desk-core/src/domain/view.rs` lines 91–127 hold no project-view body (adbdc8bc). After this change, focus moves inside the view (CP-67) with no first stop fixed.
**Why not this change:** the request rules it out: "visible focus starting on the leading line"
**Owner:** none — for shukuba-refine
**Status:** open

## Reflow of the project view, and the first three parts on screen without scrolling — record gap, handed on by development-specs (2026-12-09)
**Record:** UXD UX-A11; FDR R-22, R-108; SRS FR-30, AC-11; SDD § 6 S-1, *Reached when* ("the layout reflows in a narrow window and at 200% text")
**Product today:** no project view: `crates/ka-desk-core/src/domain/view.rs` lines 91–127 (adbdc8bc)
**Why not this change:** the request rules it out: "reflow in a narrow window and at 200% text", and "the approved look's dressing of these parts", the layout the no-scroll bar is read on. The project list keeps its reflow (CP-97).
**Owner:** none — for shukuba-refine
**Status:** open

## The trail's entries and the unpicked seeds by name — record gap, handed on by development-specs (2026-12-09)
**Record:** FDR R-19, R-23; SRS FR-28, FR-30; UXD UX-F7, UX-S7 ("Open the trail")
**Product today:** no project view (`view.rs` lines 91–127, adbdc8bc). After this change, the trail part shows a count of stations only (CP-85).
**Why not this change:** the request asks for "the trail's counts", and SDD § 6 S-1, *Not in this slice*, gives "the full lists of seeds and trail entries with their find field" to `find-and-copy`
**Owner:** none — for shukuba-refine
**Status:** open

## A running step's place in the chain — record gap, handed on by development-specs (2026-12-09)
**Record:** SDD § 6 S-1, *Reached when* ("What is running now names the running step and its place in the chain, with no role"); FDR R-105; SRS FR-25
**Product today:** no project view (`view.rs` lines 91–127, adbdc8bc). The journey server's `read_change_step` gives "one per step the walk waits on" and no chain or position (the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py` line 393, checked 2026-12-09), and no other reading gives one. So under FDR R-68 and R-21, CP-82 says the place cannot be shown yet.
**Why not this change:** no reading gives it, and the request's guardrail forbids a guess. The station's *Reached when* cannot be met as written until the server gives a chain, so the route, or the station's bar, needs placing.
**Owner:** none — for shukuba-refine
**Status:** open

## A journey reading withdrawn while a project is open — record gap, handed on by development-code-integrity (2026-12-09)
**Record:** this change's `change_spec.md` CP-73 ("A reading the server does not offer leaves each part that needs it saying it cannot be shown yet, and nothing stands in for it"), CP-83; `change_text.md`
**Product today:** `crates/ka-desk-core/src/domain/project_screen/stands.rs` draws *Where the project stands* from the held journey reading whatever the server offers (5006a5e1), so a server that stops offering `read_journey` while a project is open leaves the open stations and the seed on screen, unmarked. `change_text.md` holds no line saying the open stations or the seed cannot be shown yet. The change-step and walk-state readings are held to CP-73 in this review, because their "cannot be shown yet" lines exist.
**Why not this change:** the fix needs words the text record does not have, and the words are the content seat's, not the reviewer's. A line ka-desk writes itself would be a guess, which the request's guardrail forbids.
**Owner:** none — for shukuba-refine
**Status:** open
