# Deferred Decisions — keep-finished-steps-as-blue-stones

What this change held back, for `shukuba-refine` to place after the unit lands. Each entry is stamped with the stage that wrote it.

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries. `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner.

---

## A state word beside every step — record gap, handed on by development-specs (2026-12-26)
**Record:** `products/ka-desk/docs/UXD.md` UX-F2 step 3: "Each step carries its state as a word: done, running, waiting on you, or not reached."
**Product today:** a step line in *Running now* reads `Step: {step name}` with its place line under it, and carries no state word (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs:L112-L134`). `not reached` also needs the change's whole chain, which the journey server does not give (`products/ka-desk/docs/SDD.md` RN-21).
**Why not this change:** this change adds the word `done` for the steps it keeps. The words `running`, `waiting on you` and `not reached` bind step lines this change leaves as they are, and the request asks only for `done`.
**Owner:** none — for shukuba-refine
**Status:** open

## The change in flight and its steps in the open station's part — record gap, handed on by development-specs (2026-12-26)
**Record:** `products/ka-desk/docs/UXD.md` UX-F2 step 3: "The open station's part shows the change in flight by name, and every step of its chain in order."
**Product today:** the change in flight and its step lines are drawn in *Running now* (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs:L85-L110`), and *Where the project stands* shows the open station without them.
**Why not this change:** this requirement binds where the whole step list is drawn, which this change leaves as it is. The request asks for `done` beside the step "in the parts", and this change puts it where the step lines stand today.
**Owner:** none — for shukuba-refine
**Status:** open
