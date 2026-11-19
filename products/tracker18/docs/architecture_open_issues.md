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

### 3.1 § 9 still says the fresh-clone test clones the checkout's commit, and it no longer does
- **Raised by:** PM — 2026-11-19
- **Which record:** `nfdr.md` § 9, the bullet *The fresh-clone test uses the machine's own tools*
- **Tracked by:** `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`
- **What it blocks:** nothing is blocked; four sentences of the bullet now say something false of
  the test, and a reader of § 9 is told the test reads the repository's history.
- **Where it shows:** `tests/integration/test_fresh_clone.py` lines 185–210: `_clone` lists the
  tracked files with `git ls-files -z`, copies those on disk into a folder of the run's own with the
  product at `products/tracker18/`, makes that folder a repository and clones it.
  `grep -n "rev-parse" tests/integration/test_fresh_clone.py` prints nothing. The `data/` read
  stays (`_data_state`, lines 459, 523 and 536). Against that, § 9 (lines 509–552) says:
  1. "It clones the commit the checkout is on, not the working tree, so a run before a commit checks
     the last commit's README and code, not the edit in hand." — it should say the test builds a
     repository in a folder of its own from the product's files on disk (the index's listing, less
     the listed files missing on disk), keeps the product at `products/tracker18/`, and clones that,
     so a run checks the edit in hand.
  2. "The test reads three things of the machine: a commit of the repository's history; the system's
     own tools …; and the saved tasks under `data/`" — it reads two: the system's own tools, and the
     saved tasks under `data/` while that read stays.
  3. "Until the test changes, both reads are still in it, and what this bullet says above of cloning
     the commit holds. When it changes, this bullet says the test reads neither …" — this assumed
     both reads leave together. The history read is gone and the `data/` read is still in it; the
     sentence "the test reads neither" holds only once the `data/` read goes too.
  4. "No commit-time check catches either read: … this test reads `HEAD` while it runs." — the test
     reads no `HEAD`; the sentence holds only for the `data/` read.
- **If a document has to be written:** none; the fold is a rewrite of the § 9 bullet.
- **Answer:** confirmed with addition. Rewrite the § 9 bullet as the item's four points say. Add these: (a) the
  listing `_clone` copies from is the index's, so a file that is new on disk and was never staged
  is not in it and is not copied. The copy holds the edit in hand for tracked files that were
  edited or deleted, and holds a new file only once it is staged. (b) The bullet's "Which of the
  two is the delivery tier's" is now settled: the test took the listing, less the listed files
  missing on disk, and "is to build" becomes "builds". (c) The fail-not-skip clauses stand: `_clone`
  runs `git ls-files` with `check=True`, so with no `git`, or outside a Git repository, the run
  still fails. (d) The `data/` read is still turned down
  (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2), and it stays in the test until
  the delivery tier takes it out. "No commit-time check catches it" holds for that read alone. The
  reasoning is in `products/tracker18/docs/trail/architecture/self_answer-17.md` § 3.1.

### 3.2 § 9 turns down the history read for the pytest test only; the Behave README copy still reads it
- **Raised by:** PM — 2026-11-19
- **Which record:** `nfdr.md` § 9, the bullet *The fresh-clone test uses the machine's own tools*
  (RN-17), and whatever § 9 says of the end-to-end layer's README scenario
- **Tracked by:** `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`
- **What it blocks:** no seed can be cut for it until the record says whether the read is turned
  down there too. The seed watching the pytest test does not cover the Behave scenario.
- **Where it shows:** `.behave/features/readme_copy.py` lines 158–164: `clone_repository` runs
  `git rev-parse --show-toplevel` and `git rev-parse HEAD` and clones the checkout's commit, and its
  module docstring (lines 1–6) says the copy is "a `git clone` of the repository that holds the
  tracker's folder, at the commit that folder's checkout is on". So the Behave README scenario checks
  the last commit's README, not the edit in hand — the same read § 9 turned down for
  `tests/integration/test_fresh_clone.py` (RN-17). § 9 names that one file and says nothing of this
  one. The record should state whether the Behave scenario's copy is held to the same rule — built
  from the files on disk — or may keep the commit, and why.
- **If a document has to be written:** none.
- **Answer:** held to the same rule. § 9 should say that the Behave README scenarios build their copy from the
  files on disk and do not clone the checkout's commit. `testing_doctrine.md` § *A test reads
  nothing of the machine it runs on* holds on every layer and names a commit of the repository's
  history among the forbidden reads. Layer 7 is not excepted, and keeping the commit would be an
  exception only the owner grants, which nothing here asks for. The copy is built the way the
  pytest copy is: the index's listing, less the listed files missing on disk, made a repository in
  the scenario's scratch folder and cloned into the directory the README's clone would make. A
  file never staged is not copied. It differs in one way: it holds every file of the repository
  that holds the tracker, each at its own path, not tracker18's files alone. The README's last part
  starts tracker17 from the top of the copy
  (`.behave/features/the_readme_runs_tracker17_beside_tracker18.feature`), so a copy holding
  only tracker18 would fail that scenario. Where the scenarios run on a checkout with nothing
  uncommitted, both copies hold the same files. They differ only when the checkout holds edits,
  and then the new copy checks the edit in hand. Changing `.behave/features/readme_copy.py` is the
  delivery tier's job, and layer 7 is QA's. Until that change lands, § 9 says the scenario still
  clones the commit. No commit-time check catches that read:
  `check_test_isolation.py` reads only files its test-file pattern matches, and
  `.behave/features/readme_copy.py` matches none. § 10 gains no row, because no entry is verified
  by the scenarios. The reasoning is in
  `products/tracker18/docs/trail/architecture/self_answer-17.md` § 3.2.

**How it closes.** `product-architecture` folds it on its next run like any other item here.
