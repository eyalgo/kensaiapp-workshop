# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. A decision none of those inputs states, which
> the run wrote into the decisions document, `architecture_decisions.md`, is still a choice to confirm
> here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-21, to carry item 3.1, because both records are Settled and nothing else beside them
> would bring them back to the Principal Architect. Neither record was edited.

---

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-48's *verified by* says every harness function defaults its timer, and five of seventeen do
- **Raised by:** PM — 2026-11-21
- **Which record:** `nfdr.md` § 5, QC-48, *verified by*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. The layer-6 clause gives its reason as "that hands in no
  timer, because each defaults to `time.perf_counter`". Read against `tests/timed_run.py`, the
  harness has seventeen functions named `main`, `measure_…` or `timed_…`. Five give `timer` the
  default `time.perf_counter`: `main` (line 1821), `measure_task_volume` (582), `measure_task_edit`
  (643), `measure_label_add` (807) and `measure_label_remove` (814). The other twelve take `timer`
  with no default, so a call that leaves it out fails with a `TypeError` rather than reading the
  machine's clock. A reader checking the walk against the reason finds a reason that holds for five
  functions and not for the rest.
- **Where it shows:** `nfdr.md` lines 500 to 503. The walk the clause names is right for all
  seventeen: a call that hands in no timer either reads the clock or is an error, and neither belongs
  in the suite. Only the reason is overstated. The draft for the fold: "because five of them default
  it to `time.perf_counter` and the rest require it, so such a call either reads the machine's clock
  through the harness or fails". Whether the same sentence should then name the walk's own module is
  the fold's call.
- **If a document has to be written:** none. The fold is `product-architecture`'s.
- **Answer:** confirmed with addition. Fold the draft's correction of the reason, with two changes. First, drop the count: say that some of these functions default `timer` to `time.perf_counter` and the rest take it with no default, so a call that hands in no timer either reads the machine's clock through the harness or fails. "Five" goes false the next time a measurement is added, and QC-48 itself says a change that adds a listed action adds it to the run. The walk's rule, a call that hands in no timer, does not depend on which functions have a default, and the reason should not either. Second, RN-28's *What the files say* bullet makes the same false claim ("`main` and each of its measurements default their `timer` to `time.perf_counter`"). At version 19 the harness already had seventeen such functions and five defaults, so that reading was wrong when it was written. Leave RN-28 as history, and mark the bullet corrected, the way RN-28 already carries an *Amended at version 20* note. The walk, its four call sites and § 10's row stay as they are. The reasoning is `products/tracker18/docs/trail/architecture/self_answer-29.md` § 3.1.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
