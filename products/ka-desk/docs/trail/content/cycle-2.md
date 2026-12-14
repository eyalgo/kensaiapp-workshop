# CONTENT open issues — ka-desk

> Companion to `CONTENT.md`. The Content Manager authored the verbal language non-interactively;
> this file holds the calls it made and wants your sign-off on — each with the reason behind it,
> and what moves underneath it if you override — plus the few things it genuinely could not
> settle.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**,
> then re-run `product-content`. It folds your answers into `CONTENT.md` and drops the resolved
> items. When nothing is left open, `product-content` **deletes this file**: no file = the verbal
> language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git refuses
> to remove a file with uncommitted edits in it — so an uncommitted answer stops that run before
> it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the Content Manager folds them in, it first copies
> this file whole to `docs/trail/content/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 comes from outside this run.** The verbal language is read by everyone who writes a string,
> and a seat downstream can find a pattern it has no rule for. It is recorded there, answered here,
> and folded by the same run.

> The PM opened this companion on 2026-12-14, from the product's live mark wording and age
> calculation. No producing Content Manager run wrote it. Sections 3.1–3.2 ask for the standing
> wording rules those marks need.

---

## 1. Open issues

None.

## 2. Choices to confirm

None.

## 3. Raised from downstream — an item from a seat that did not write the verbal language

### 3.1 The verbal language has no pattern for an item being new, updated or no longer given

- **Raised by:** PM — 2026-12-14
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** A standing wording rule for marks already drawn beside changed items; implementation can keep working while this is settled.
- **Where it shows:** `CONTENT.md:134-199` defines Error, Empty, Loading, Partial and Recovered, but no item-change mark. Its terminology reserves "change" for a unit of work (`CONTENT.md:99`). The product draws "New · {age}", "Updated · {age}" and "Something shown here before is no longer given · {age}" (`crates/ka-desk-core/src/domain/words.rs:275-279`), including a header mark. UXD UX-I8 requires a persistent word beside a changed item (`UXD.md:442`). These are item updates rather than a whole screen's recovery or emptiness.
- **If a document has to be written:** The Content Manager's `product-content` round should give `CONTENT.md` the applicable message pattern and terminology, preserving the established meaning of "change"; no new document is requested.
- **Answer:** Add a standing pattern for item updates, including the header's state update. Reserve "change" for the unit of work already defined in `CONTENT.md:99`. Use "New" for an item newly shown after an earlier reading, and "Updated" for an observed difference in an item already shown. For something no longer supplied, say that information shown before is no longer given; never infer deletion, completion or a cause. These distinctions follow the existing marks (`crates/ka-desk-core/src/domain/words.rs:275-279`) and the lasting-word requirement (`UXD.md:442`). Keep the mark beside its item under that requirement. A first reading or an unavailable reading alone must not be described as a new item or an update; distinguish retained old information from a newly observed difference (`crates/ka-desk-core/src/domain/change_marks.rs:146-166,190-215`). Treat these as wording rules for the existing states, without adding actions or changing their lifetime. The age meaning is answered separately in item 3.2. Reasoning: `products/ka-desk/docs/trail/content/self_answer-2.md`. (stand-in answer, not the owner's)

### 3.2 A mark's age needs a stated meaning distinct from the time of an event on disk

- **Raised by:** PM — 2026-12-14
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** A wording rule that prevents a mark's elapsed time from claiming when an unseen disk event happened; implementation can keep working while this is settled.
- **Where it shows:** `CONTENT.md:80-84` defines relative time forms and separates a reading's time from a run's start, but does not state the origin of a mark's age. The same three live strings use that age (`crates/ka-desk-core/src/domain/words.rs:275-279`). The ledger stamps a newly observed difference at the drawing's supplied moment and retains its stamp across unchanged answers (`crates/ka-desk-core/src/domain/change_marks.rs:156-166,190-215`). Recovery can therefore show an older event for the first time; the mark is not a timestamp supplied for that disk event. UXD UX-I8 distinguishes state changes from clocks (`UXD.md:442`).
- **If a document has to be written:** The Content Manager's `product-content` round should state in `CONTENT.md` how mark ages are described without implying knowledge of an event time the readings do not give; no new document is requested.
- **Answer:** State that an item mark's age is elapsed time since ka-desk first showed that marked difference in this project view. It is not the time of the underlying disk event, the latest reading, or the run's start. The implementation stamps the drawing's supplied moment and derives age from that stamp (`crates/ka-desk-core/src/domain/change_marks.rs:156-166`; `crates/ka-desk-core/src/domain/change_marks/place.rs:66-68`). Where a bare age would imply an event time, qualify it as when the update was first shown; "Update first shown <age>" is an illustrative wording pattern, not final copy. Apply that meaning to new items, updated items, the header and the line for information no longer given. Recovery may reveal an older event for the first time, so never describe that event as having happened just now. An unchanged reading must not be worded as a newly observed update (`crates/ka-desk-core/src/domain/change_marks/compare.rs:43-49`). Keep the existing relative-time forms and the distinction between an old reading's age and a run's start (`CONTENT.md:80-84`). If a mark's time is unavailable, do not claim "just now"; use the existing unavailable-time rule (`CONTENT.md:83`). This defines wording, without changing the age calculation or the experience's mark lifetime (`UXD.md:442`). Reasoning: `products/ka-desk/docs/trail/content/self_answer-2.md`. (stand-in answer, not the owner's)

**How it closes.** `product-content` folds it on its next run exactly as it folds §§ 1–2.
