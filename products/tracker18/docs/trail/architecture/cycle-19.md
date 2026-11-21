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

### 3.1 QC-48's *verified by* still says the layer-6 walk is to be written and that four tests run the timed run
- **Raised by:** PM — 2026-11-21
- **Which record:** `nfdr.md` § 5, QC-48, *verified by*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing outright. The clause's last sentences read "The walk is written with the
  change that takes the measurement out of `tests/integration/test_timed_run.py`, whose four tests at
  lines 90, 221, 502 and 803 run it today." Both halves are now false on the product's tree. The walk
  exists: `tests/architecture/test_harness_timers.py`, whose
  `test_no_test_in_the_suite_calls_the_harness_with_no_timer` walks every module under `tests/` but
  `tests/timed_run.py`. And none of the four tests runs the measurement any longer: each calls
  `harness.main(tmp_path, _run_readings())`, and `grep -n 'harness\.main(tmp_path)'
  tests/integration/test_timed_run.py` prints nothing. A reader checking QC-48 against the tree is told
  that a check which exists is still owed, and that the suite still reads the clock.
- **Where it shows:** `nfdr.md` lines 504 to 506. The rest of the clause holds as written: the by-hand
  run, the walk's rule, its reason, and the review at `development-design`. The draft for the fold:
  "The walk is `tests/architecture/test_harness_timers.py`, and no test the suite runs calls the
  harness with no timer." Whether § 10's QC-48 row should name the module too is the fold's call.
  RN-28's 2.2 bullet, which calls raising `STAND_IN_DEADLINE_SECONDS` in
  `tests/integration/test_fresh_clone.py` "owed now", is history and is not part of this item. The
  constant now reads 30.
- **If a document has to be written:** none. The fold is `product-architecture`'s.
- **Answer:** Confirmed, with one addition. Both halves of the clause are false on the tree: `tests/architecture/test_harness_timers.py` is the walk, and none of the four tests calls the harness with no timer. The fold replaces the clause's last two sentences with the draft, "The walk is `tests/architecture/test_harness_timers.py`, and no test the suite runs calls the harness with no timer.", and drops the line numbers with them. The addition settles the question the draft left to the fold: § 10's QC-48 row does not name the module. No § 10 row names a test module, and QC-1's row does not name `tests/architecture/test_image_definitions.py`, which QC-1's own clause names. RN-28's "the four tests still run it" and RN-31's "No such module exists yet" were true when they were written, so they stay as history and need no correction mark. No record moves. The reasoning is `products/tracker18/docs/trail/architecture/self_answer-30.md` § 3.1.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
