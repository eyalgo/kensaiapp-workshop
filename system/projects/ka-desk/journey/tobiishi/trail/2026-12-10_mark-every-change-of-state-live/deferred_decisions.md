# Deferred Decisions — mark-every-change-of-state-live

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design's `prompts/design.md` § *Step 7 — Cold-read pass*);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design's `prompts/design.md` § *Pre-flight*, development-plan Step 2, development-implementation `prompts/review.md` Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## A movement in the scene when a step's state changes — record gap, handed on by development-specs (2026-12-10)
**Record:** `products/ka-desk/docs/UXD.md` UX-F2 step 5 ("the step's state changes with a movement in the list and in the scene"), read with FDR R-57
**Product today:** the scene redraws a newer view by removing, keeping and adding its objects and re-arranging them, with no effect started (`products/ka-desk/web/src/view/scene.ts` lines 101–112)
**Why not this change:** the scene is a behaviour this change leaves as it is; the change marks a change of state in the parts and the header, and moves that mark (change_spec CP-503 to CP-505, CP-512). The request asks for a mark "in the part that changed" and the existing rise, not for scene movement
**Owner:** none — for shukuba-refine
**Status:** open

## A mark for `read_change_step` or `read_walk_states` becoming not offered or offered again — record gap, handed on by development-specs (2026-12-10)
**Record:** `products/ka-desk/docs/fdr.md` R-57 and R-61; `products/ka-desk/docs/UXD.md` UX-I8, read on *Running now* and the header when one of those two readings comes or goes
**Product today:** only the journey reading's withdrawal and return draw a change line, in *Where the project stands* and *Walked so far* (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 27–32); *Running now* draws none (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs`)
**Why not this change:** the change marks differences between two answers of the same reading (change_spec CP-502), and keeps a reading's coming and going as it is; the request asks for "each change of state the three readings report" and says "a part that cannot be shown yet gets no change line saying it changed"
**Owner:** none — for shukuba-refine
**Status:** open

## Waiting items' marks, movement and announcement — record gap, handed on by development-specs (2026-12-10)
**Record:** `products/ka-desk/docs/UXD.md` UX-I8 (a waiting kind newly given joins Part 1 and the header count "with a movement and a word") and UX-A9 (a new waiting item is announced)
**Product today:** *What waits on you* draws fixed lines only, "Nothing waits on you that ka-desk can show." above one line for each kind that can't be shown yet (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs` lines 183–195)
**Why not this change:** the request's words: "Also out: waiting items and their announcement, because nothing waits that ka-desk can show in this slice"
**Owner:** none — for shukuba-refine
**Status:** open
