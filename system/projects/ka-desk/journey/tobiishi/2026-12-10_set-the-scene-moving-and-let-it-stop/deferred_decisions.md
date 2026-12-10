# Deferred Decisions — set-the-scene-moving-and-let-it-stop

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design's `prompts/design.md` § *Step 7 — Cold-read pass*);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design's `prompts/design.md` § *Pre-flight*, development-plan Step 2, development-implementation `prompts/review.md` Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## Waiting motion and quieter background motion — record gap, handed on by development-specs (2026-12-10)
**Record:** `docs/fdr.md` R-58 and R-127; `docs/UXD.md` UX-I7; `docs/DESIGN.md` § Components, *Motion*, the rows *Waiting stone*, *Waiting ripples*, *Waiting ball* and *Leading waiting panel* and the paragraph "Waiting owns attention"; the quieter half of `docs/nfdr.md` QC-13
**Product today:** ka-desk shows no waiting item; the waiting part leads with "Nothing waits on you that ka-desk can show." (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 196). After this change the background motion keeps its full amplitude whatever the waiting part holds (`change_spec.md` CP-477, CP-492 (c)).
**Why not this change:** the request rules it out: "Also out: the waiting animations and the quieter background motion while something waits (FDR R-58, R-127), because in this slice nothing waits that ka-desk can show".
**Owner:** none — for shukuba-refine
**Status:** open

## A word and a movement for every change of state — record gap, handed on by development-specs (2026-12-10)
**Record:** `docs/fdr.md` R-57 and R-61; `docs/UXD.md` UX-I8 ("marked in words beside the item, such as 'Done 2 min ago' or 'New · just now'")
**Product today:** the view gives a change line only when the journey reading stops being given or comes back, in "Where the project stands" and "Walked so far" (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 15–34). A step appearing in "Running now", a station opening or the header's words changing is redrawn with no change word, so it has no mark to move or to keep under pause.
**Why not this change:** the requirement binds the words the core gives for each kind of state change, which this change leaves as it is; the request asks only for "the live state change's short rise of the changed mark", which CP-481 gives every change line the view does give.
**Owner:** none — for shukuba-refine
**Status:** open

## What ka-desk does when it cannot tell whether macOS asks for reduced motion — direction, deferred by development-specs (2026-12-10)
**Request fragment:** "reads macOS's reduced-motion setting live through `native-services`"
**Why deferred:** no safe default exists without new words. Running motion could move against a preference the owner set in macOS; stopping it with no word saying why leaves a state on screen with no word, against UXD UX-A3; and "Motion reduced by macOS" would claim what ka-desk does not know. The words for the case are the content seat's. Whether the case can arise at all depends on how the design reads the setting.
**Options seen:** run motion and log the failure; stop motion and show a new line saying the setting could not be read; stop motion silently.
**Owner:** none — for shukuba-refine
**Status:** open

## CP-488's "the ring itself does not move", during the entrance of the panel that holds focus — reading set aside by development-design (2026-12-10)
**Spec lines:** CP-488, "The focus ring of the focused control is wholly visible and covered by nothing at every moment of every effect … and the ring itself does not move or animate", read strictly for the panel that holds focus while its entrance runs.
**Conflict:** CP-479 has every reading panel of an opening screen enter with DESIGN.md's *Panel entrance* (a 22px rise with opacity), and CP-480 places focus before the entrance, which on the project view is a control inside a part. QA's committed scenario "Opening the project view runs the parts' entrance in reading order …" requires each part to enter "partly transparent or away from its resting place". A panel that fades in hides the ring of the control inside it; a panel that rises carries that ring 22px with it.
**Reading taken:** the panel holding focus when the entrance starts enters by its rise alone, at full opacity, so its ring is wholly visible and covered by nothing at every moment, and has no motion of its own: it moves only as its control moves with the panel (DESIGN.md *Focus*: "The ring is immediate, does not animate"). The first key press, pointer press, scroll or focus change ends the entrance at once. This keeps CP-479, CP-480 and QA's scenario, and sets aside only the strict reading that the ring may not change place on screen during those 0.8 seconds.
**Owner:** none — for shukuba-refine
**Status:** open

## `crates/ka-desk-core` has no required architecture test — packet departure, handed on by development-design (2026-12-10)
**Packet line:** `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*: "The required architecture test checks the rule for every unit of two or more modules", run with `cargo modules dependencies --lib --acyclic -p <crate>` and `cargo-modules` installed at the version the product pins. The obligation it refines is `<CORE>/doctrine/engineering/testing_doctrine.md` § *The required architecture test*: a change that touches such a unit with no architecture test carries the test. The product's record is `products/ka-desk/docs/nfdr.md` QC-47.
**Code:** `products/ka-desk/crates/ka-desk-core`, which this change touches in `src/ports/` and `src/domain/` (a new `domain/desk/motion.rs`, and `desk.rs`, `desk/following.rs`, `session.rs`, `screen.rs`, `view.rs`, `view/project.rs`, `scene.rs`, `project_screen.rs`, `project_screen/changed.rs`, `words.rs`). `crates/ka-desk-core/tests/` does not exist. The three cycles NFDR RN-31 names, between `domain/project_screen.rs` and `running.rs`, `stands.rs` and `changed.rs`, stand as they are. This change adds no cycle.
**Why not this change:** NFDR RN-31 says "the card owes that line before a change can add the test and pass its gates", and on 2026-12-10 the card's `Setup command:` and `Dependencies command:` in `system/projects/ka-desk/project.md` still do not install `cargo-modules`. The request rules the test and RN-31's three cycles out for that reason ("Also out: … `ka-desk-core`'s QC-47 architecture test with RN-31's three cycles"). The two previous units handed on the same test for the same reason (`ka-desk · tobiishi · 2026-12-09_keep-the-project-view-truthful` and `ka-desk · tobiishi · 2026-12-10_draw-the-scene-and-the-turned-columns`, each in its `deferred_decisions.md`). Once the card installs the tool, the next change that touches the core adds the test and breaks the three cycles.
**Owner:** none — for shukuba-refine
**Status:** open

## `web/src/motion/index.ts` holds the controller's assembly — packet departure, handed on by development-plan (2026-12-10)
**Packet line:** `<CORE>/doctrine/engineering/languages/typescript/layout.md` line 53, "**`index.ts` holds re-exports and nothing else.**", and line 57, "An area whose `index.ts` contains a function is the same defect the floor names".
**Code:** `products/ka-desk/web/src/motion/index.ts`, new in this change, which `change_design.md` § 2 gives the job "Assembles the motion controller behind one handle" and § 3 Sub-job E has export `createMotion`.
**Why not this change:** following the line needs a module of `web/src/motion/` for the assembly, and `change_design.md` § 2 lists none whose job is that: each of the other seven files has one job of its own, and moving `createMotion` into one of them would give it a second. The design's file list is binding on the plan. No Accepted ADR, NFDR or FDR sets the packet line aside.
**Owner:** none — for shukuba-refine
**Status:** open
