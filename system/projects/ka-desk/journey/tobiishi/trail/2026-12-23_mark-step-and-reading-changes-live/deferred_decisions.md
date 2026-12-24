# Deferred Decisions — mark-step-and-reading-changes-live

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design's `prompts/design.md` § *Step 7 — Cold-read pass*);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design's `prompts/design.md` § *Pre-flight*, development-plan Step 2, development-implementation `prompts/review.md` Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## A mark beside the header's state words when `read_walk_states` is withdrawn or comes back — record gap, handed on by development-specs (2026-12-23)
**Record:** `products/ka-desk/docs/UXD.md` UX-I8 ("marked in words beside the item"), read with FDR R-57 and R-61 on the header when `read_walk_states` stops being offered or is offered again
**Product today:** the header's state words change between "Walk running" and "State cannot be shown yet" with no mark, because a header mark is given only from one walk-states answer to the next (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs` lines 163–166; `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs` line 62)
**Why not this change:** the change marks the reading's coming and going in *Running now* (change_spec CP-574 to CP-579) and leaves the header as it is (CP-581). The request asks for a word in "the parts those readings feed"
**Owner:** none — for shukuba-refine
**Status:** open

## The journey reading's withdrawal and return lines staying through the same project opened again — record gap, handed on by development-specs (2026-12-23)
**Record:** `products/ka-desk/docs/UXD.md` UX-I8 ("The word stays after the movement ends, until that item changes again or the owner switches project")
**Product today:** every opening, the same project's included, starts a new open project with no journey line, so "No longer given by KensaiApp's journey server · {age}" and the "shown again" lines end when the owner opens the same project again (`products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs` line 222; `products/ka-desk/crates/ka-desk-core/src/domain/project.rs` line 137)
**Why not this change:** the change keeps CP-439's lines exactly as they are (change_spec CP-581). The new lines for `read_change_step` and `read_walk_states` follow UX-I8 (CP-577). The request asks for nothing about the journey reading's lines
**Owner:** none — for shukuba-refine
**Status:** open
