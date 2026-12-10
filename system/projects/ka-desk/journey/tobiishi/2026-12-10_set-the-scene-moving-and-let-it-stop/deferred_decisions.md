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
