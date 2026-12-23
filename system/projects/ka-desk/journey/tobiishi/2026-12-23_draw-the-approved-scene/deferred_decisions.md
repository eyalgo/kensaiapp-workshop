# Deferred Decisions — draw-the-approved-scene

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry is stamped with the stage that wrote it.

---

## A step-state change's movement in the scene — record gap, handed on by development-specs (2026-12-23)
**Record:** `products/ka-desk/docs/fdr.md` R-57; `products/ka-desk/docs/UXD.md` UX-F2 step 5
**Product today:** a newer scene is redrawn in place with no transition for a step that changes state (`products/ka-desk/web/src/view/scene.ts` lines 101–113)
**Why not this change:** the request rules it out: "Out of this change, and still the station's own for later units: a step-state change's movement in the scene" (the station's 2026-12-14 deferral)
**Owner:** none — for shukuba-refine
**Status:** open

## Every step of the running chain as stones — record gap, handed on by development-specs (2026-12-23)
**Record:** `products/ka-desk/docs/UXD.md` UX-S14 ("The steps of the change in flight as stones"); `products/ka-desk/docs/SRS.md` FR-25; `products/ka-desk/docs/fdr.md` R-105
**Product today:** the scene draws one stone for each step `read_change_step` gives and no finished or coming step, because no reading gives the chain (`products/ka-desk/crates/ka-desk-core/src/domain/scene.rs` lines 29–43; `products/ka-desk/docs/SDD.md` RN-21)
**Why not this change:** the request rules it out: "no steps the readings do not give are invented"
**Owner:** none — for shukuba-refine
**Status:** open

## The seeds not yet picked as rings with their count — record gap, handed on by development-specs (2026-12-23)
**Record:** `products/ka-desk/docs/UXD.md` UX-S14 ("the seeds not yet picked as rings with their count in words")
**Product today:** the scene draws stones, gates and posts only, and no reading gives the unpicked seeds (`products/ka-desk/crates/ka-desk-core/src/domain/scene.rs` lines 12–26; SDD § 6 S-1: the seeds not yet picked say they cannot be shown yet)
**Why not this change:** the request rules it out: "no seed rings … invented"
**Owner:** none — for shukuba-refine
**Status:** open

## The finish line on the horizon — record gap, handed on by development-specs (2026-12-23)
**Record:** `products/ka-desk/docs/UXD.md` UX-S14 ("the finish line on the horizon")
**Product today:** the scene draws no finish bar and no finish label, and no reading gives the finish line (`products/ka-desk/crates/ka-desk-core/src/domain/scene.rs` lines 12–26; SDD § 6 S-1: the finish line's place says it cannot be shown yet). This change draws the sun as the landmark only, with no finish words (change_spec.md CP-541)
**Why not this change:** the request rules it out: "The sun is the finish landmark and draws no finish words, because the finish line cannot be shown yet"
**Owner:** none — for shukuba-refine
**Status:** open

## What waits, in the scene, and the quieter background while it waits — record gap, handed on by development-specs (2026-12-23)
**Record:** `products/ka-desk/docs/UXD.md` UX-I7; `products/ka-desk/docs/fdr.md` R-58, R-127; `products/ka-desk/docs/DESIGN.md` § *Motion* ("Waiting owns attention", and the *Waiting stone*, *Waiting ripples* and *Waiting ball* rows)
**Product today:** the view never gives a waiting item in this build (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs` lines 118–130), and the ambient motions have no branch for attention (`products/ka-desk/web/src/motion/ambient.ts` lines 17–62)
**Why not this change:** it binds a state the product never enters today, and the request does not ask for it. NFDR QC-13's check that background motion keeps running with each waiting kind is folded into this change (change_spec.md CP-563)
**Owner:** none — for shukuba-refine
**Status:** open
