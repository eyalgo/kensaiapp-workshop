# Deferred Decisions — 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design's `prompts/design.md` § *Step 7 — Cold-read pass*);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design's `prompts/design.md` § *Pre-flight*, development-plan Step 2, development-implementation `prompts/review.md` Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## CP-597's "each part says the journey is being read" — reading set aside by development-design (2026-12-24)
**Spec lines:** CP-597, the bullet *While the opening's first reading is in flight*: "each part says the journey is being read, as for every opening (UXD UX-S1)"; CP-611 *The parts*, "a part whose first reading is in flight still says the journey is being read"; CP-603 *Journey lines*, "beside the words saying the journey is being read"; the CP-597 Examples row, "each part says the journey is being read".
**Conflict:** the build does not do this for any opening today. While an opening of the same project is in flight, the project view is still the project that was open before it (`crates/ka-desk-core/src/domain/desk/opening.rs` lines 217–232: the new `OpenProject` replaces it only when the answer lands). That project's parts draw what they drew before. Only *Running now* says "Reading the journey", and only while the change-step or walk-states reading is unread (`crates/ka-desk-core/src/domain/project_screen/running.rs` lines 28–31). *Where the project stands* says nothing while unread. QA's record raised the same question (note 3).
**Reading taken:** the in-flight views stay exactly as today, and the kept withdrawal line stands beside whatever each part says in them, in its words, under its key, with its age still counted from before. The spec states the "being read" words as what every opening already does ("as for every opening"), and the request asks only that the journey reading's lines be kept through the same project opened again. So this reading delivers the request, keeps today's opening views, and adds no words to the parts.
**Owner:** none — for shukuba-refine
**Status:** open

## CP-611's and CP-603's "Not read yet" in the header — reading set aside by development-design (2026-12-24)
**Spec lines:** CP-611 *The header*, "or 'Not read yet' before the project's first reading"; CP-603 *What the server does not give*, "the same project opened again draws 'Not read yet' beside the mark until the journey is read"; the CP-611 Examples row 1, "Until the journey is read, the header reads 'Not read yet' with the mark beside it".
**Conflict:** the header never reads "Not read yet" in this build. Its words are "Walk running" or "State cannot be shown yet" (`crates/ka-desk-core/src/domain/project_screen.rs` lines 75–81). The committed test `the_state_never_reads_resting` asserts that the state and the title never hold "Not read yet" (`crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` lines 42–63). CP-601 also keeps the header's words "as today in every case". FDR R-26's "Not read yet" is not built, and this change does not build it.
**Reading taken:** the header's words stay as today. A mark of CP-592 kept through the same project opened again stands beside "State cannot be shown yet" while the walk-states reading is unread or not given, and never reads "Resting". This keeps the committed test and CP-601, and still delivers what CP-611 protects: the mark stands beside the words and never in their place. QA's record took the same reading (note 5).
**Owner:** none — for shukuba-refine
**Status:** open
