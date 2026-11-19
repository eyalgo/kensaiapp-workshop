# Architecture open issues — tracker18

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the SRS, the SDD
> and the FDR.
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

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 § 9 still says the fresh-clone test reads the saved tasks under `data/`, and it no longer does
- **Raised by:** PM — 2026-11-19
- **Which record:** `nfdr.md` § 9, the bullet *The fresh-clone test uses the machine's own tools*
  (RN-17, RN-21)
- **Tracked by:** `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`
- **What it blocks:** nothing is blocked; five sentences of the bullet now say something false of
  the test, and a reader of § 9 is told the test still reads the operator's saved tasks.
- **Where it shows:** `tests/integration/test_fresh_clone.py` no longer reads `data/`:
  `grep -n "_data_state" tests/integration/test_fresh_clone.py` prints nothing,
  `grep -n -E 'PRODUCT_ROOT / "data"'` on the same file prints nothing, and
  `grep -n -i -E "saved task|read.*data/|data/.*(before|after)"` on it prints nothing. The checks
  that § 9 says already fail for a run that writes there still exist:
  `test_the_first_line_check_refuses_a_location_outside_the_clone` (line 428) and
  `test_the_page_check_refuses_a_page_that_is_not_the_first_run_page` (line 444) in that file,
  `test_default_location_is_the_product_data_directory` in `tests/integration/test_saved_data.py`
  (line 211), and `test_default_location_and_clock_are_reached_only_where_the_clauses_allow` in
  `tests/architecture/test_reach.py` (line 195). Against that, `nfdr.md` says:
  1. Lines 523–525: "Before and after the run, the test reads every file under the product's `data/`
     folder, to check the run left the operator's saved tasks alone" — it reads none of them.
  2. Lines 525–528: "The test reads two things of the machine: the system's own tools …; and the
     saved tasks under `data/` … They are two questions, not one (RN-16)." — it reads one thing of
     the machine, the system's own tools.
  3. Lines 545–549: "**The saved-tasks read is still in it.** The test is to drop its
     before-and-after comparison of `data/` … Until it lands, the test reads the files under
     `data/`. When it lands, this bullet says the test reads none of them, and drops this sentence."
     — the comparison is gone, so the bullet's own instruction applies: it says the test reads none
     of the files under `data/`, and the sentence goes.
  4. Lines 549–551: "No commit-time check catches the `data/` read: `check_test_isolation.py` looks
     for …" — there is no `data/` read left for a check to catch.
  5. The version line (line 5) says "the `data/` read, still turned down, stays until the delivery
     tier takes it out" — that is the history of version 12 and may stay, but the next version's
     line should say the read is out.
- **If a document has to be written:** none; the fold is a rewrite of the § 9 bullet.
- **Answer:** Confirmed, with three additions. All five corrections hold against the test file: it
  reads nothing under `data/`. Rewrite the § 9 bullet to say the test reads one thing of the
  machine, the system's own tools (`git`, `/bin/sh` and the command folders). Drop the before-and-
  after `data/` sentence, its "Git ignores that folder (QC-47)" clause, the "two questions, not
  one" sentence, "The saved-tasks read is still in it" with its "Until it lands…" instruction,
  and the "No commit-time check catches the `data/` read" sentence. QC-47 itself does not change.
  The additions: (a) the opening "The history read and the saved-tasks read are turned down … and
  neither needs an exception to come out" now reads as one sentence saying both reads are out.
  The old "The history read is out" / "The saved-tasks read is still in it" pair goes. The
  bullet cites the change by what it did, never by its journey key. (b) The sentence naming what
  catches a run that writes into the operator's saved tasks stays, as the reason the comparison
  could go. It names the four tests by name and not by line number:
  `test_the_first_line_check_refuses_a_location_outside_the_clone` and
  `test_the_page_check_refuses_a_page_that_is_not_the_first_run_page` in
  `tests/integration/test_fresh_clone.py`, `test_default_location_is_the_product_data_directory`
  in `tests/integration/test_saved_data.py`, and
  `test_default_location_and_clock_are_reached_only_where_the_clauses_allow` in
  `tests/architecture/test_reach.py`. (c) The Review Notes that record the read (RN-15 to
  RN-18 and RN-21) stay as they are, as history. The new version gets its own note. Nothing is left open, so
  the document returns to Settled, § 10 gains no row and no record moves. Reasoning:
  `products/tracker18/docs/trail/architecture/self_answer-18.md` § 3.1.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
