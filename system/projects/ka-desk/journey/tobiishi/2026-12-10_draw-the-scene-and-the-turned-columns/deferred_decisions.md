# Deferred Decisions — draw-the-scene-and-the-turned-columns

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design's `prompts/design.md` § *Step 7 — Cold-read pass*);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design's `prompts/design.md` § *Pre-flight*, development-plan Step 2, development-implementation `prompts/review.md` Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## The motion of the scene and the parts — record gap, handed on by development-specs (2026-12-10)
**Record:** `products/ka-desk/docs/fdr.md` R-57, R-58 and R-127; `products/ka-desk/docs/UXD.md` UX-I7, UX-I8 (its movement), UX-I19 and UX-S14 (*Success*, "Its motion follows UX-I7, UX-I16 and UX-A7"); `products/ka-desk/docs/DESIGN.md` § Elevation & Depth, *Pointer turn*
**Product today:** nothing on the screen moves. `products/ka-desk/web/src/style.css` lines 4–5 say "Nothing here moves: there is no animation, no transition", and lines 32–33 set `animation: none` and `transition: none` on every element. There is no `web/src/motion/` module. After this change the scene stands still too (the change's CP-463).
**Why not this change:** the request rules it out: "Nothing moves yet: no animation and no transition is added", and "Not in this change, and left for the next units on the same station: all motion".
**Owner:** none — for shukuba-refine
**Status:** open

## The "Pause motion" control, and macOS reduced motion stopping motion — record gap, handed on by development-specs (2026-12-10)
**Record:** `products/ka-desk/docs/fdr.md` R-59, R-60, R-61 (a change of state marked without movement) and R-126; `products/ka-desk/docs/UXD.md` UX-I16 and UX-A7; `products/ka-desk/docs/nfdr.md` QC-13's motion tests, which turn the pause control and reduced motion on in turn
**Product today:** the header holds no pause control (`products/ka-desk/web/src/view/header.ts` has no match for "Pause" or "pause"). Because nothing moves, nothing moves with reduced motion on either (the base's `with_reduced_motion_emulated…` test passes).
**Why not this change:** the request rules it out: "Not in this change, and left for the next units on the same station: all motion, the header's 'Pause motion' control and macOS reduced motion (UX-I7, UX-I8's movement, UX-I16, UX-A7)". QC-13's motion tests bind animations, and this change adds none.
**Owner:** none — for shukuba-refine
**Status:** open

## Focus starting on the leading line — record gap, handed on by development-specs (2026-12-10)
**Record:** `products/ka-desk/docs/fdr.md` R-65 (its first stop on the project view); `products/ka-desk/docs/UXD.md` UX-I14 ("When a project view opens, focus is on the leading waiting item … With partial waiting information and no given item waiting, it starts on 'Nothing waits on you that ka-desk can show'")
**Product today:** when the project view appears, focus goes to its first button, which is the first "Copy path" control, else the view itself (`products/ka-desk/web/src/view/project-view.ts` line 156, focused at `products/ka-desk/web/src/view/renderer.ts` line 114).
**Why not this change:** the request rules it out: "Not in this change, and left for the next units on the same station: … visible focus starting on the leading line". This change keeps the reading and Tab order as it is (the change's CP-456) and keeps focus uncovered (CP-460).
**Owner:** none — for shukuba-refine
**Status:** open
