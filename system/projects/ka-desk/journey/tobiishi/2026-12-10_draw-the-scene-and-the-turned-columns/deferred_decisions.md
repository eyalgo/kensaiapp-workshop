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

## `crates/ka-desk-core` has no required architecture test — packet departure, handed on by development-design (2026-12-10)
**Packet line:** `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*: "The required architecture test checks the rule for every unit of two or more modules", with "The cycle command is `cargo modules dependencies --lib --acyclic -p <crate>` … `cargo-modules` is installed at the version the product pins for it". The obligation it refines is `<CORE>/doctrine/engineering/testing_doctrine.md` § *The required architecture test*: a change that touches such a unit with no architecture test carries the test, covering the forbidden edges, no import cycle and the list of the unit's public items. The product's record is `products/ka-desk/docs/nfdr.md` QC-47.
**Code:** `products/ka-desk/crates/ka-desk-core`, a crate of many modules that this change touches in `src/domain/` (a new `domain/scene.rs`, and `project_screen.rs`, `view/project.rs`, `view.rs`, `screen/project.rs`, `domain.rs`). `crates/ka-desk-core/tests/` does not exist. No test checks the crate's modules for an import cycle or holds its public items. `crates/ka-desk-app/tests/architecture.rs` checks QC-5's forbidden edges over the core's manifest. The three cycles NFDR RN-31 names, between `domain/project_screen.rs` and its children `running.rs`, `stands.rs` and `changed.rs`, stand as they are. This change adds no cycle.
**Why not this change:** NFDR QC-47 puts `cargo-modules` in the card's `Setup command:` and `Dependencies command:`, and RN-31 says "the card owes that line before a change can add the test and pass its gates". On 2026-12-10 neither line in `system/projects/ka-desk/project.md` names it, and `cargo modules --version` answered "no such command" where this design was made. The cycle check needs the tool. So does the public-items list, which this product would take from the same tool. Adding the test here would fail the card's `Test command:` in every environment, which breaks the change's CP-471. The card is the PM's, and the change spec reads QC-47 the same way (Locked Answers, Gap 10). The previous unit handed on the same test for the same reason (`ka-desk · tobiishi · 2026-12-09_keep-the-project-view-truthful`, `deferred_decisions.md`, its first entry). Once the card installs the tool, the change that adds the test also breaks RN-31's three cycles.
**Owner:** none — for shukuba-refine
**Status:** open
